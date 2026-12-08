#!/usr/bin/env python3
"""Generate ZenLauncher's original motion backgrounds and ambient music.

The native launcher reads a tiny indexed frame-pack format (JPEG frames) so it
needs no FFmpeg/Java runtime dependency on Android. Music is original additive
synthesis, stored as 22.05 kHz mono PCM and played by Starling's native mixer.
No Minecraft code, textures, melodies, or sounds are used. Requires numpy and Pillow.
"""
from __future__ import annotations

import math
import struct
import wave
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

HERE = Path(__file__).resolve().parents[1]
# Support both the original workspace/design location and the copy shipped in the fork.
ROOT = HERE if (HERE / "upstream").is_dir() else HERE.parent
ASSETS = ROOT / "upstream/crates/horizon-client/assets"
PREVIEW = ROOT / "preview/assets"
ASSETS.mkdir(parents=True, exist_ok=True)
PREVIEW.mkdir(parents=True, exist_ok=True)

W, H = 640, 360
FPS = 12
FRAMES = 72
TAU = math.tau
MAGIC = b"ZENVID1\0"
HEADER = struct.Struct("<8sIIII8x")
ENTRY = struct.Struct("<QQ")


def lerp(a, b, t):
    return a + (b - a) * t


def mix(c1, c2, t):
    return tuple(int(lerp(a, b, t)) for a, b in zip(c1, c2))


def gradient(top, bottom, split=None):
    y = np.linspace(0, 1, H, dtype=np.float32)[:, None, None]
    a = np.array(top, dtype=np.float32)[None, None, :]
    b = np.array(bottom, dtype=np.float32)[None, None, :]
    arr = np.repeat(a * (1 - y) + b * y, W, axis=1)
    if split:
        sy, sc = split
        v = np.clip((np.linspace(0, 1, H, dtype=np.float32) - sy) * 5, 0, 1)[:, None, None]
        arr = arr * (1 - v) + np.array(sc, dtype=np.float32)[None, None, :] * v
    return Image.fromarray(np.uint8(np.clip(arr, 0, 255)), "RGB")


def stars(draw, t, count=90, color=(190, 210, 255), ymax=230, seed=7):
    rng = np.random.default_rng(seed)
    xs = rng.integers(8, W - 8, count)
    ys = rng.integers(8, ymax, count)
    phases = rng.random(count) * TAU
    sizes = rng.integers(0, 3, count)
    for x, y, ph, s in zip(xs, ys, phases, sizes):
        a = 0.35 + 0.65 * (0.5 + 0.5 * math.sin(3 * t + ph))
        c = tuple(int(v * a) for v in color)
        r = 0.6 + s * 0.45
        draw.ellipse((x - r, y - r, x + r, y + r), fill=c)


def mountain_layer(draw, base, amplitude, color, phase=0.0, step=28, seed=1):
    rng = np.random.default_rng(seed)
    pts = [(-40, H + 20), (-40, base)]
    x = -40
    while x < W + 40:
        y = base - amplitude * (0.35 + 0.65 * rng.random()) + math.sin(x * 0.015 + phase) * amplitude * 0.22
        pts.append((x, y))
        x += step
    pts.extend([(W + 40, H + 20)])
    draw.polygon(pts, fill=color)


def voxel_island(draw, x, y, scale, palette, t):
    """A chunky floating island with grass cap and stratified stone."""
    top = palette[0]
    side = palette[1]
    dark = palette[2]
    # Underside tapers in blocky steps.
    widths = [10, 10, 9, 8, 7, 5, 3]
    for row, w in enumerate(widths):
        bx = x - w * scale / 2
        by = y + row * scale
        c = side if row < 3 else dark
        draw.rectangle((bx, by, bx + w * scale, by + scale), fill=c)
        draw.rectangle((bx, by, bx + w * scale, by + max(1, scale * 0.16)), fill=mix(c, (255, 255, 255), 0.08))
        for col in range(w):
            if (row + col) % 3 == 0:
                sx = bx + col * scale
                draw.rectangle((sx, by + scale * 0.28, sx + scale * 0.42, by + scale * 0.75), fill=dark)
    draw.rectangle((x - 5.5 * scale, y - scale, x + 5.5 * scale, y), fill=top)
    draw.rectangle((x - 5.5 * scale, y - scale, x + 5.5 * scale, y - scale * 0.72), fill=mix(top, (140, 255, 190), 0.18))
    # Tiny blocks and a tree silhouette.
    for i in range(6):
        bx = x - 4.2 * scale + i * 1.45 * scale
        bh = scale * (0.45 + 0.25 * math.sin(i * 2.1))
        draw.rectangle((bx, y - scale - bh, bx + scale * 0.65, y - scale), fill=mix(top, (20, 80, 55), 0.35))
    tx, ty = x + 1.7 * scale, y - scale
    draw.rectangle((tx, ty - 3.2 * scale, tx + 0.45 * scale, ty), fill=(53, 34, 37))
    for dx, dy, r in [(-0.8, -3.0, 1.5), (0.5, -3.5, 1.7), (-0.1, -4.3, 1.35)]:
        cx, cy = tx + dx * scale, ty + dy * scale
        draw.rectangle((cx - r * scale / 2, cy - r * scale / 2, cx + r * scale / 2, cy + r * scale / 2), fill=(25, 92, 70))


def glow_layer(base, painter, blur):
    layer = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    painter(ImageDraw.Draw(layer))
    layer = layer.filter(ImageFilter.GaussianBlur(blur))
    return Image.alpha_composite(base.convert("RGBA"), layer)


def night_frame(t):
    base = gradient((4, 6, 18), (31, 20, 61), (0.58, (67, 39, 93))).convert("RGBA")
    d = ImageDraw.Draw(base)
    stars(d, t, 110, ymax=245)
    # Moon and halo.
    mx, my = 505 + 4 * math.sin(t), 76 + 2 * math.cos(t)
    halo = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    hd = ImageDraw.Draw(halo)
    for r, a in [(54, 10), (40, 18), (28, 35)]:
        hd.ellipse((mx - r, my - r, mx + r, my + r), fill=(150, 170, 255, a))
    base = Image.alpha_composite(base, halo.filter(ImageFilter.GaussianBlur(15)))
    d = ImageDraw.Draw(base)
    d.ellipse((mx - 18, my - 18, mx + 18, my + 18), fill=(218, 226, 255))
    d.ellipse((mx - 11, my - 13, mx + 2, my), fill=(195, 207, 246))
    d.ellipse((mx + 3, my + 3, mx + 12, my + 12), fill=(188, 201, 242))
    # Slow cloud bands.
    for i in range(4):
        cx = (i * 190 + 45 * math.sin(t + i)) % (W + 180) - 90
        cy = 105 + i * 27
        d.rounded_rectangle((cx, cy, cx + 150, cy + 10), 5, fill=(79, 66, 117, 38))
    mountain_layer(d, 247, 52, (24, 22, 50), t * 0.25, 34, 11)
    mountain_layer(d, 278, 42, (17, 19, 39), -t * 0.2, 26, 12)
    # Floating islands with a gentle periodic bob.
    voxel_island(d, 430 + 7 * math.sin(t), 202 + 4 * math.cos(t), 7, ((57, 132, 92), (49, 48, 72), (30, 29, 49)), t)
    voxel_island(d, 178 + 5 * math.cos(t), 236 + 3 * math.sin(t), 4, ((45, 107, 83), (42, 42, 64), (26, 27, 45)), t)
    # Waterfall streaks, phase-locked to the loop.
    for i in range(12):
        px = 425 + i * 1.15
        py = 252 + ((i * 13 + t * 36) % 58)
        d.line((px, py, px - 1, py + 10), fill=(95, 194, 226, 125), width=1)
    mountain_layer(d, 322, 30, (9, 13, 27), t * 0.12, 22, 13)
    # Fireflies / embers.
    for i in range(20):
        px = 70 + (i * 97) % 520 + 8 * math.sin(t * 2 + i)
        py = 210 + (i * 37) % 105 + 7 * math.cos(t * 2 + i * 0.7)
        a = int(90 + 100 * (0.5 + 0.5 * math.sin(t * 3 + i)))
        d.ellipse((px - 1, py - 1, px + 1, py + 1), fill=(116, 244, 208, a))
    return base.convert("RGB")


def crystal(draw, x, y, h, w, phase, palette):
    colors = palette
    pts = [(x, y - h), (x + w * 0.55, y - h * 0.58), (x + w, y), (x + w * 0.35, y + h * 0.08), (x - w * 0.45, y)]
    draw.polygon(pts, fill=colors[0])
    draw.polygon([(x, y - h), (x + w * 0.12, y), (x - w * 0.45, y)], fill=colors[1])
    draw.polygon([(x, y - h), (x + w * 0.55, y - h * 0.58), (x + w * 0.12, y)], fill=colors[2])
    draw.line((x, y - h, x + w * 0.12, y), fill=(225, 255, 255, 130), width=1)


def crystal_frame(t):
    base = gradient((4, 7, 22), (10, 29, 47), (0.62, (12, 50, 62))).convert("RGBA")
    d = ImageDraw.Draw(base)
    # Cave ceiling and distant columns.
    rng = np.random.default_rng(31)
    for i in range(15):
        x = i * 52 - 20
        dep = rng.integers(18, 64)
        d.polygon([(x, 0), (x + 45, 0), (x + 31, dep), (x + 12, dep + 18)], fill=(9 + i % 3 * 3, 14, 30))
    for i in range(9):
        x = i * 88 - 25 + 4 * math.sin(t + i)
        d.rectangle((x, 145 + i % 3 * 14, x + 28, H), fill=(10 + i % 2 * 4, 24 + i % 3 * 4, 39))
        d.rectangle((x + 5, 155 + i % 3 * 14, x + 11, H), fill=(16, 43, 57))
    # Pool and reflections.
    d.rectangle((0, 286, W, H), fill=(7, 24, 37))
    for i in range(24):
        y = 292 + i * 3
        shift = 14 * math.sin(t * 2 + i * 0.8)
        d.line((80 + shift + (i % 4) * 90, y, 230 + shift + (i % 4) * 90, y), fill=(32, 105, 124, 80), width=1)
    # Crystal glow behind clusters.
    def glow(draw):
        for x, y, h, w, p in [(150, 294, 112, 30, 0), (470, 296, 145, 36, 1), (535, 302, 82, 24, 2)]:
            pulse = 0.75 + 0.25 * math.sin(t * 2 + p)
            draw.ellipse((x - 65, y - h - 35, x + 65, y + 25), fill=(45, 220, 240, int(28 * pulse)))
    base = glow_layer(base, glow, 24)
    d = ImageDraw.Draw(base)
    palettes = [((74, 226, 238), (28, 126, 166), (139, 252, 255)), ((161, 109, 255), (80, 48, 164), (216, 181, 255)), ((74, 245, 190), (26, 143, 129), (177, 255, 232))]
    for x, y, h, w, p in [(150, 294, 112, 30, 0), (470, 296, 145, 36, 1), (535, 302, 82, 24, 2)]:
        crystal(d, x, y, h, w, t, palettes[p])
        crystal(d, x - 26, y + 2, h * 0.62, w * 0.7, t + 1, palettes[p])
        crystal(d, x + 25, y + 4, h * 0.52, w * 0.65, t + 2, palettes[p])
    # Floating spores.
    for i in range(28):
        px = (i * 83 + 18 * math.sin(t + i)) % W
        py = 80 + (i * 47) % 210 + 9 * math.cos(t * 1.5 + i)
        a = int(80 + 120 * (0.5 + 0.5 * math.sin(t * 3 + i)))
        d.ellipse((px - 1.2, py - 1.2, px + 1.2, py + 1.2), fill=(109, 246, 238, a))
    return base.convert("RGB")


def aurora_ribbon(draw, t, offset, color):
    pts_top, pts_bottom = [], []
    for x in range(-20, W + 21, 12):
        y = 82 + offset + 26 * math.sin(x * 0.011 + t + offset * 0.03) + 12 * math.sin(x * 0.023 - t * 2)
        thick = 25 + 15 * (0.5 + 0.5 * math.sin(x * 0.008 + t * 2))
        pts_top.append((x, y))
        pts_bottom.append((x, y + thick))
    draw.polygon(pts_top + list(reversed(pts_bottom)), fill=color)


def pine(draw, x, y, s, color):
    draw.rectangle((x - s * 0.08, y - s * 0.2, x + s * 0.08, y), fill=mix(color, (25, 20, 30), 0.5))
    for i in range(3):
        yy = y - s * (0.25 + i * 0.22)
        ww = s * (0.42 - i * 0.09)
        draw.polygon([(x, yy - s * 0.45), (x - ww, yy), (x + ww, yy)], fill=color)


def aurora_frame(t):
    base = gradient((3, 7, 23), (17, 31, 58), (0.68, (42, 54, 83))).convert("RGBA")
    d = ImageDraw.Draw(base)
    stars(d, t, 130, ymax=250, seed=19)
    # Aurora curtains on a separate layer for a soft optical glow.
    aurora = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    ad = ImageDraw.Draw(aurora)
    aurora_ribbon(ad, t, 18, (55, 245, 185, 46))
    aurora_ribbon(ad, -t * 0.7, 62, (104, 115, 255, 35))
    aurora_ribbon(ad, t * 0.5 + 1.2, 104, (194, 92, 255, 24))
    base = Image.alpha_composite(base, aurora.filter(ImageFilter.GaussianBlur(9)))
    d = ImageDraw.Draw(base)
    # Moon low on the horizon.
    d.ellipse((85, 162, 113, 190), fill=(221, 233, 255))
    mountain_layer(d, 246, 64, (28, 38, 66), t * 0.15, 31, 41)
    mountain_layer(d, 282, 52, (19, 29, 51), -t * 0.12, 25, 42)
    # Snow caps.
    for i in range(8):
        x = 25 + i * 88
        y = 226 + 18 * math.sin(i * 1.7)
        d.polygon([(x, y - 30), (x - 15, y + 2), (x + 16, y + 2)], fill=(154, 178, 209))
    d.rectangle((0, 315, W, H), fill=(12, 22, 39))
    for i in range(16):
        pine(d, i * 47 - 12, 342 + i % 3 * 5, 35 + i % 4 * 9, (9, 27, 35))
    # Drifting snow.
    for i in range(42):
        px = (i * 71 + 20 * math.sin(t + i)) % W
        py = (i * 43 + t * 24) % H
        r = 0.7 + i % 3 * 0.45
        d.ellipse((px - r, py - r, px + r, py + r), fill=(220, 237, 255, 120 + i % 4 * 20))
    return base.convert("RGB")


def write_pack(path: Path, maker):
    entries = []
    payload = bytearray()
    offset = HEADER.size + FRAMES * ENTRY.size
    preview_frames = []
    for i in range(FRAMES):
        frame = maker(TAU * i / FRAMES)
        if i in (0, 18, 36, 54):
            preview_frames.append(frame)
        from io import BytesIO
        buf = BytesIO()
        frame.save(buf, format="JPEG", quality=76, optimize=True, subsampling=2)
        data = buf.getvalue()
        entries.append((offset, len(data)))
        payload.extend(data)
        offset += len(data)
    with path.open("wb") as f:
        f.write(HEADER.pack(MAGIC, W, H, FPS, FRAMES))
        for entry in entries:
            f.write(ENTRY.pack(*entry))
        f.write(payload)
    # A lightweight animated preview used by the browser prototype only.
    preview_frames[0].save(
        PREVIEW / (path.stem + ".webp"),
        format="WEBP",
        save_all=True,
        append_images=preview_frames[1:],
        duration=420,
        loop=0,
        quality=82,
        method=4,
    )
    print(f"{path.name}: {path.stat().st_size / 1024 / 1024:.2f} MiB")


def note(n):
    return 440.0 * 2 ** ((n - 69) / 12)


def synth_track(chords, melody, seed=1):
    rate = 22050
    duration = 32.0
    n = int(rate * duration)
    out = np.zeros(n, dtype=np.float64)
    rng = np.random.default_rng(seed)

    def add(sig, start, gain=1.0, pan=0.0):
        i = int(start * rate)
        if i >= n:
            return
        count = min(len(sig), n - i)
        out[i:i + count] += sig[:count] * gain

    def pad(freq, length, phase):
        tt = np.arange(int(length * rate)) / rate
        env = np.minimum(tt / 0.8, 1) * np.minimum((length - tt) / 1.1, 1)
        env = np.clip(env, 0, 1) ** 1.4
        sig = (np.sin(TAU * freq * tt + phase)
               + 0.32 * np.sin(TAU * freq * 2.002 * tt + phase * 0.7)
               + 0.13 * np.sin(TAU * freq * 3.001 * tt + 0.4))
        return sig * env

    def bell(freq, length=2.8):
        tt = np.arange(int(length * rate)) / rate
        env = (1 - np.exp(-tt * 90)) * np.exp(-tt * 2.2)
        sig = (np.sin(TAU * freq * tt)
               + 0.38 * np.sin(TAU * freq * 2.01 * tt) * np.exp(-tt * 1.5)
               + 0.16 * np.sin(TAU * freq * 3.98 * tt) * np.exp(-tt * 3.0))
        return sig * env

    # Eight four-second chords. Voicings stay in a gentle mid register.
    for ci, chord in enumerate(chords):
        start = ci * 4.0
        for vi, midi in enumerate(chord):
            f = note(midi)
            add(pad(f, 4.8, vi * 0.7 + ci * 0.2), start, 0.033)
            add(pad(f * 1.0018, 4.8, vi * 0.7 + ci * 0.2 + 0.12), start, 0.014)
        # Rounded root bass.
        tt = np.arange(int(3.8 * rate)) / rate
        bass = np.sin(TAU * note(chord[0] - 12) * tt) * (1 - np.exp(-tt * 8)) * np.exp(-tt * 0.55)
        add(bass, start, 0.055)

    # Original motif: sparse bell/piano notes with a quiet echo.
    for k, (beat, midi, gain) in enumerate(melody):
        start = beat * 0.5
        sig = bell(note(midi))
        add(sig, start, gain)
        add(sig, start + 0.37, gain * 0.24)
        add(sig, start + 0.74, gain * 0.09)

    # Very soft air, smoothed to avoid a synthetic hiss.
    noise = rng.normal(0, 1, n)
    kernel = np.ones(180) / 180
    air = np.convolve(noise, kernel, mode="same")
    out += air * 0.012
    # Gentle bus saturation and loop-safe edges.
    out = np.tanh(out * 1.3)
    edge = int(rate * 0.035)
    out[:edge] *= np.linspace(0, 1, edge)
    out[-edge:] *= np.linspace(1, 0, edge)
    peak = np.max(np.abs(out))
    if peak > 0:
        out *= 0.68 / peak
    return np.int16(np.clip(out, -1, 1) * 32767)


def write_music(path: Path, chords, melody, seed):
    pcm = synth_track(chords, melody, seed).astype("<i2")
    path.write_bytes(pcm.tobytes())
    print(f"{path.name}: {path.stat().st_size / 1024 / 1024:.2f} MiB")


def main():
    write_pack(ASSETS / "zen-video-night.bin", night_frame)
    write_pack(ASSETS / "zen-video-crystal.bin", crystal_frame)
    write_pack(ASSETS / "zen-video-aurora.bin", aurora_frame)

    # D minor, C major and E minor ambient progressions; melodies are original.
    write_music(
        ASSETS / "zen-music-night.pcm",
        [[50, 57, 62, 65], [46, 53, 58, 62], [41, 48, 53, 57], [48, 55, 60, 64],
         [43, 50, 55, 58], [46, 53, 58, 62], [45, 52, 57, 61], [50, 57, 62, 65]],
        [(0, 74, .10), (3, 77, .085), (6, 81, .08), (10, 77, .075),
         (14, 72, .09), (18, 74, .08), (22, 77, .075), (26, 76, .08),
         (30, 73, .075), (34, 69, .09), (38, 72, .08), (42, 74, .075),
         (46, 77, .08), (50, 76, .07), (54, 73, .075), (58, 74, .09)],
        11,
    )
    write_music(
        ASSETS / "zen-music-crystal.pcm",
        [[48, 55, 60, 64], [45, 52, 57, 60], [41, 48, 53, 57], [43, 50, 55, 59],
         [40, 47, 52, 55], [45, 52, 57, 60], [41, 48, 53, 57], [43, 50, 55, 59]],
        [(1, 76, .085), (4, 79, .075), (8, 81, .07), (12, 79, .075),
         (16, 76, .08), (20, 72, .085), (24, 74, .075), (28, 76, .07),
         (32, 79, .08), (36, 77, .075), (40, 76, .07), (44, 72, .08),
         (48, 74, .075), (52, 76, .07), (56, 79, .075), (60, 76, .085)],
        23,
    )
    write_music(
        ASSETS / "zen-music-aurora.pcm",
        [[40, 47, 52, 55], [36, 43, 48, 52], [43, 50, 55, 59], [38, 45, 50, 54],
         [45, 52, 57, 60], [40, 47, 52, 55], [47, 54, 59, 62], [38, 45, 50, 54]],
        [(0, 71, .09), (4, 74, .08), (7, 78, .075), (12, 76, .08),
         (16, 74, .075), (20, 71, .085), (24, 69, .075), (28, 71, .08),
         (32, 74, .085), (36, 76, .075), (40, 78, .07), (44, 76, .08),
         (48, 74, .075), (52, 71, .08), (56, 69, .075), (60, 71, .09)],
        37,
    )


if __name__ == "__main__":
    main()
