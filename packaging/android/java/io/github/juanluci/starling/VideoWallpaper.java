package io.github.juanluci.starling;

import android.content.Context;
import android.content.res.AssetFileDescriptor;
import android.graphics.Rect;
import android.media.Image;
import android.media.MediaCodec;
import android.media.MediaExtractor;
import android.media.MediaFormat;
import android.util.Log;

import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicLong;

/** MediaCodec MP4 wallpaper decoder; only small RGBA frames cross into the Vulkan HUD atlas. */
final class VideoWallpaper {
    private static final String TAG = "FURUES-Wallpaper";
    private static final int FRAME_WIDTH = 384;
    private static final int FRAME_HEIGHT = 216;
    private static final int FRAME_BYTES = FRAME_WIDTH * FRAME_HEIGHT * 4;
    private static final int BUFFER_HEADER_BYTES = Long.BYTES;
    private static final AtomicLong NEXT_SEQUENCE = new AtomicLong();
    private static final Object LOCK = new Object();

    private static String selected = "none";
    private static boolean activityPaused;
    private static Player player;

    private VideoWallpaper() {}

    static void select(Context context, String requested) {
        String next = "yellow".equals(requested) || "purple".equals(requested)
                ? requested : "none";
        Player old = null;
        synchronized (LOCK) {
            if (!selected.equals(next)) {
                selected = next;
                old = player;
                player = null;
            }
        }
        if (old != null) old.stopAndJoin();
        ensurePlayer(context);
    }

    static void pause() {
        Player current;
        synchronized (LOCK) {
            activityPaused = true;
            current = player;
        }
        if (current != null) current.setPaused(true);
    }

    static void resume(Context context) {
        synchronized (LOCK) {
            activityPaused = false;
        }
        ensurePlayer(context);
    }

    static void stop() {
        Player old;
        synchronized (LOCK) {
            activityPaused = true;
            selected = "none";
            old = player;
            player = null;
        }
        if (old != null) old.stopAndJoin();
    }

    private static void ensurePlayer(Context context) {
        Player start = null;
        synchronized (LOCK) {
            if (!activityPaused && !"none".equals(selected) && player == null) {
                start = new Player(context.getApplicationContext(), selected);
                player = start;
            } else if (player != null) {
                player.setPaused(activityPaused);
            }
        }
        if (start != null) start.start();
    }

    static long frameSequence() {
        Player current;
        synchronized (LOCK) {
            current = player;
        }
        return current == null ? 0 : current.frameSequence();
    }

    static ByteBuffer copyFrame() {
        Player current;
        synchronized (LOCK) {
            current = player;
        }
        return current == null ? null : current.copyFrame();
    }

    private static final class Player implements Runnable {
        private final Context context;
        private final String preset;
        private final AtomicBoolean running = new AtomicBoolean(true);
        private final Object playbackLock = new Object();
        private byte[] frontPixels = new byte[FRAME_BYTES];
        private byte[] backPixels = new byte[FRAME_BYTES];
        private final ByteBuffer directFrame = ByteBuffer
                .allocateDirect(BUFFER_HEADER_BYTES + FRAME_BYTES)
                .order(ByteOrder.BIG_ENDIAN);
        private volatile long sequence;
        private volatile boolean hasFrame;
        private volatile boolean paused;
        private long playbackStartNs;
        private long pausedTotalNs;
        private long pauseStartedNs;
        private Thread thread;

        Player(Context context, String preset) {
            this.context = context;
            this.preset = preset;
        }

        void start() {
            thread = new Thread(this, "FURUES-wallpaper-" + preset);
            thread.setPriority(Thread.NORM_PRIORITY - 1);
            thread.start();
        }

        long frameSequence() {
            return hasFrame ? sequence : 0;
        }

        synchronized ByteBuffer copyFrame() {
            if (!hasFrame) return null;
            directFrame.clear();
            directFrame.putLong(sequence);
            directFrame.put(frontPixels);
            directFrame.flip();
            return directFrame;
        }

        void setPaused(boolean pause) {
            synchronized (playbackLock) {
                if (paused == pause) return;
                long now = System.nanoTime();
                if (pause) {
                    pauseStartedNs = now;
                    paused = true;
                } else {
                    pausedTotalNs += now - pauseStartedNs;
                    paused = false;
                    playbackLock.notifyAll();
                }
            }
        }

        void stopAndJoin() {
            running.set(false);
            synchronized (playbackLock) {
                playbackLock.notifyAll();
            }
            Thread worker = thread;
            if (worker != null && worker != Thread.currentThread()) {
                worker.interrupt();
                try {
                    worker.join(1500);
                } catch (InterruptedException interrupted) {
                    Thread.currentThread().interrupt();
                }
            }
        }

        @Override
        public void run() {
            MediaExtractor extractor = new MediaExtractor();
            MediaCodec decoder = null;
            AssetFileDescriptor asset = null;
            try {
                if (!running.get()) return;
                asset = context.getAssets().openFd("wallpapers/" + preset + "-background.mp4");
                extractor.setDataSource(
                        asset.getFileDescriptor(), asset.getStartOffset(), asset.getLength());
                int videoTrack = -1;
                MediaFormat videoFormat = null;
                for (int i = 0; i < extractor.getTrackCount(); i++) {
                    MediaFormat format = extractor.getTrackFormat(i);
                    String mime = format.getString(MediaFormat.KEY_MIME);
                    if (mime != null && mime.startsWith("video/")) {
                        videoTrack = i;
                        videoFormat = format;
                        break;
                    }
                }
                if (videoTrack < 0 || videoFormat == null) {
                    throw new IOException("Wallpaper MP4 has no video track: " + preset);
                }
                extractor.selectTrack(videoTrack);
                String mime = videoFormat.getString(MediaFormat.KEY_MIME);
                if (mime == null) throw new IOException("Wallpaper video MIME is missing");
                decoder = MediaCodec.createDecoderByType(mime);
                decoder.configure(videoFormat, null, null, 0);
                decoder.start();
                resetPlaybackClock();
                int sourceFps = videoFormat.containsKey(MediaFormat.KEY_FRAME_RATE)
                        ? videoFormat.getInteger(MediaFormat.KEY_FRAME_RATE) : 30;
                long minimumPresentIntervalUs = 1_000_000L / Math.max(1, Math.min(60, sourceFps));

                MediaCodec.BufferInfo info = new MediaCodec.BufferInfo();
                boolean inputEnded = false;
                long firstPresentationUs = -1;
                long lastPresentedUs = -1;
                while (running.get()) {
                    if (!awaitUnpaused()) break;
                    if (!inputEnded) {
                        int input = decoder.dequeueInputBuffer(5000);
                        if (input >= 0) {
                            ByteBuffer inputBuffer = decoder.getInputBuffer(input);
                            if (inputBuffer == null) {
                                decoder.queueInputBuffer(
                                        input, 0, 0, 0, MediaCodec.BUFFER_FLAG_END_OF_STREAM);
                                inputEnded = true;
                            } else {
                                inputBuffer.clear();
                                int size = extractor.readSampleData(inputBuffer, 0);
                                if (size < 0) {
                                    decoder.queueInputBuffer(
                                            input, 0, 0, 0, MediaCodec.BUFFER_FLAG_END_OF_STREAM);
                                    inputEnded = true;
                                } else {
                                    long presentationUs = extractor.getSampleTime();
                                    decoder.queueInputBuffer(input, 0, size, presentationUs, 0);
                                    extractor.advance();
                                }
                            }
                        }
                    }

                    int output = decoder.dequeueOutputBuffer(info, 5000);
                    if (output == MediaCodec.INFO_OUTPUT_FORMAT_CHANGED
                            || output == MediaCodec.INFO_OUTPUT_BUFFERS_CHANGED
                            || output == MediaCodec.INFO_TRY_AGAIN_LATER) {
                        continue;
                    }
                    if (output < 0) continue;

                    boolean endOfStream = (info.flags & MediaCodec.BUFFER_FLAG_END_OF_STREAM) != 0;
                    boolean shouldPresent = info.size > 0
                            && (lastPresentedUs < 0
                                    || info.presentationTimeUs - lastPresentedUs >= minimumPresentIntervalUs);
                    boolean converted = false;
                    Image image = null;
                    try {
                        if (shouldPresent) {
                            if (firstPresentationUs < 0) firstPresentationUs = info.presentationTimeUs;
                            image = decoder.getOutputImage(output);
                            converted = image != null && convertImage(image, backPixels);
                            if (converted) {
                                lastPresentedUs = info.presentationTimeUs;
                            }
                        }
                    } finally {
                        if (image != null) image.close();
                        decoder.releaseOutputBuffer(output, false);
                    }

                    if (converted && awaitPresentation(info.presentationTimeUs, firstPresentationUs)) {
                        publishFrame();
                    }
                    if (endOfStream) {
                        extractor.seekTo(0, MediaExtractor.SEEK_TO_PREVIOUS_SYNC);
                        decoder.flush();
                        inputEnded = false;
                        firstPresentationUs = -1;
                        lastPresentedUs = -1;
                        resetPlaybackClock();
                    }
                }
            } catch (Exception error) {
                if (running.get()) Log.e(TAG, "Could not play the " + preset + " MP4 wallpaper", error);
            } finally {
                running.set(false);
                if (decoder != null) {
                    try { decoder.stop(); } catch (Exception ignored) {}
                    try { decoder.release(); } catch (Exception ignored) {}
                }
                try { extractor.release(); } catch (Exception ignored) {}
                if (asset != null) {
                    try { asset.close(); } catch (IOException ignored) {}
                }
            }
        }

        private void resetPlaybackClock() {
            synchronized (playbackLock) {
                playbackStartNs = System.nanoTime();
                pausedTotalNs = 0;
                pauseStartedNs = paused ? playbackStartNs : 0;
            }
        }

        private boolean awaitUnpaused() throws InterruptedException {
            synchronized (playbackLock) {
                while (running.get() && paused) playbackLock.wait(100);
                return running.get();
            }
        }

        private boolean awaitPresentation(long presentationUs, long firstPresentationUs)
                throws InterruptedException {
            long frameOffsetNs = Math.max(0, presentationUs - firstPresentationUs) * 1000;
            synchronized (playbackLock) {
                while (running.get()) {
                    if (paused) {
                        playbackLock.wait(100);
                        continue;
                    }
                    long elapsed = System.nanoTime() - playbackStartNs - pausedTotalNs;
                    long remaining = frameOffsetNs - elapsed;
                    if (remaining <= 0) return true;
                    playbackLock.wait(Math.max(1, Math.min(20, remaining / 1_000_000)));
                }
                return false;
            }
        }

        private void publishFrame() {
            synchronized (this) {
                if (!running.get()) return;
                byte[] swap = frontPixels;
                frontPixels = backPixels;
                backPixels = swap;
                sequence = NEXT_SEQUENCE.incrementAndGet();
                hasFrame = true;
            }
        }

        private static boolean convertImage(Image image, byte[] rgba) {
            if (image.getFormat() != android.graphics.ImageFormat.YUV_420_888) {
                Log.w(TAG, "Unexpected decoder image format: " + image.getFormat());
                return false;
            }
            Image.Plane[] planes = image.getPlanes();
            if (planes == null || planes.length < 3) return false;
            ByteBuffer yBuffer = planes[0].getBuffer();
            ByteBuffer uBuffer = planes[1].getBuffer();
            ByteBuffer vBuffer = planes[2].getBuffer();
            int yBase = yBuffer.position();
            int uBase = uBuffer.position();
            int vBase = vBuffer.position();
            int yRow = planes[0].getRowStride();
            int yPixel = planes[0].getPixelStride();
            int uRow = planes[1].getRowStride();
            int uPixel = planes[1].getPixelStride();
            int vRow = planes[2].getRowStride();
            int vPixel = planes[2].getPixelStride();
            Rect crop = image.getCropRect();
            int cropWidth = crop.width();
            int cropHeight = crop.height();
            if (cropWidth <= 0 || cropHeight <= 0 || yPixel <= 0 || uPixel <= 0 || vPixel <= 0) {
                return false;
            }
            for (int outY = 0; outY < FRAME_HEIGHT; outY++) {
                int sourceY = crop.top + outY * cropHeight / FRAME_HEIGHT;
                int chromaY = sourceY / 2;
                for (int outX = 0; outX < FRAME_WIDTH; outX++) {
                    int sourceX = crop.left + outX * cropWidth / FRAME_WIDTH;
                    int yIndex = yBase + sourceY * yRow + sourceX * yPixel;
                    int uIndex = uBase + chromaY * uRow + (sourceX / 2) * uPixel;
                    int vIndex = vBase + chromaY * vRow + (sourceX / 2) * vPixel;
                    if (yIndex >= yBuffer.limit() || uIndex >= uBuffer.limit()
                            || vIndex >= vBuffer.limit()) return false;
                    int y = yBuffer.get(yIndex) & 0xff;
                    int u = (uBuffer.get(uIndex) & 0xff) - 128;
                    int v = (vBuffer.get(vIndex) & 0xff) - 128;
                    int c = Math.max(0, y - 16);
                    int pixel = (outY * FRAME_WIDTH + outX) * 4;
                    rgba[pixel] = (byte) clamp((298 * c + 409 * v + 128) >> 8);
                    rgba[pixel + 1] = (byte) clamp((298 * c - 100 * u - 208 * v + 128) >> 8);
                    rgba[pixel + 2] = (byte) clamp((298 * c + 516 * u + 128) >> 8);
                    rgba[pixel + 3] = (byte) 0xff;
                }
            }
            return true;
        }

        private static int clamp(int value) {
            return Math.max(0, Math.min(255, value));
        }
    }
}
