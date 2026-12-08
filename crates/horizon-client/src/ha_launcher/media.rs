//! ZenLauncher's original motion backgrounds and generative ambient music.
//!
//! The video files are compact indexed JPEG frame packs, not a new runtime video
//! framework: Android gets smooth 12 fps cover-fit artwork without an FFmpeg
//! dependency, a Java surface, or a growing HUD atlas. Music is original 32-second
//! PCM played through Starling's existing native audio mixer.
use crate::ha_launcher::client::audio::Audio;
use crate::ha_launcher::client::resource_source::ResourceSource;
use serde::{Deserialize, Serialize};
use std::{
    cell::RefCell,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicU8, Ordering},
    },
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VideoBackground {
    None,
    #[default]
    NightDrift,
    CrystalCaverns,
    AuroraPeaks,
}

impl VideoBackground {
    pub const ALL: [Self; 4] = [
        Self::None,
        Self::NightDrift,
        Self::CrystalCaverns,
        Self::AuroraPeaks,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Still Artwork",
            Self::NightDrift => "Night Drift",
            Self::CrystalCaverns => "Crystal Caverns",
            Self::AuroraPeaks => "Aurora Peaks",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::None => "Original ZenLauncher key art",
            Self::NightDrift => "Floating islands · moonlit waterfall",
            Self::CrystalCaverns => "Glowing crystals · quiet spores",
            Self::AuroraPeaks => "Northern lights · drifting snow",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::None => Self::NightDrift,
            Self::NightDrift => Self::CrystalCaverns,
            Self::CrystalCaverns => Self::AuroraPeaks,
            Self::AuroraPeaks => Self::None,
        }
    }

    fn pack(self) -> Option<&'static [u8]> {
        match self {
            Self::None => None,
            Self::NightDrift => Some(include_bytes!("../../assets/zen-video-night.bin")),
            Self::CrystalCaverns => Some(include_bytes!("../../assets/zen-video-crystal.bin")),
            Self::AuroraPeaks => Some(include_bytes!("../../assets/zen-video-aurora.bin")),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MusicTrack {
    #[default]
    MidnightBlocks,
    CrystalLullaby,
    AuroraDreams,
}

impl MusicTrack {
    pub const ALL: [Self; 3] = [
        Self::MidnightBlocks,
        Self::CrystalLullaby,
        Self::AuroraDreams,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::MidnightBlocks => "Midnight Blocks",
            Self::CrystalLullaby => "Crystal Lullaby",
            Self::AuroraDreams => "Aurora Dreams",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::MidnightBlocks => Self::CrystalLullaby,
            Self::CrystalLullaby => Self::AuroraDreams,
            Self::AuroraDreams => Self::MidnightBlocks,
        }
    }

    fn pcm(self) -> &'static [u8] {
        match self {
            Self::MidnightBlocks => include_bytes!("../../assets/zen-music-night.pcm"),
            Self::CrystalLullaby => include_bytes!("../../assets/zen-music-crystal.pcm"),
            Self::AuroraDreams => include_bytes!("../../assets/zen-music-aurora.pcm"),
        }
    }
}

static VIDEO: AtomicU8 = AtomicU8::new(1);

fn video_u8(value: VideoBackground) -> u8 {
    match value {
        VideoBackground::None => 0,
        VideoBackground::NightDrift => 1,
        VideoBackground::CrystalCaverns => 2,
        VideoBackground::AuroraPeaks => 3,
    }
}

fn video_from_u8(value: u8) -> VideoBackground {
    match value {
        2 => VideoBackground::CrystalCaverns,
        3 => VideoBackground::AuroraPeaks,
        1 => VideoBackground::NightDrift,
        _ => VideoBackground::None,
    }
}

/// Set the selected clip and whether performance settings temporarily disable it.
pub fn configure_video(background: VideoBackground, disabled: bool) {
    VIDEO.store(
        if disabled { 0 } else { video_u8(background) },
        Ordering::Relaxed,
    );
}

pub fn video_background() -> VideoBackground {
    video_from_u8(VIDEO.load(Ordering::Relaxed))
}

pub fn video_enabled() -> bool {
    video_background() != VideoBackground::None
}

const MAGIC: &[u8; 8] = b"ZENVID1\0";
const HEADER: usize = 32;
const ENTRY: usize = 16;

struct FramePack<'a> {
    bytes: &'a [u8],
    width: u32,
    height: u32,
    fps: u32,
    count: usize,
}

impl<'a> FramePack<'a> {
    fn new(bytes: &'a [u8]) -> Option<Self> {
        let read_u32 = |at: usize| -> Option<u32> {
            let raw: [u8; 4] = bytes.get(at..at.checked_add(4)?)?.try_into().ok()?;
            Some(u32::from_le_bytes(raw))
        };
        if bytes.get(..8)? != MAGIC.as_slice() {
            return None;
        }
        let width = read_u32(8)?;
        let height = read_u32(12)?;
        let fps = read_u32(16)?.max(1);
        let count = read_u32(20)? as usize;
        if width == 0 || height == 0 || count == 0 || count > 4096 {
            return None;
        }
        let table_end = HEADER.checked_add(count.checked_mul(ENTRY)?)?;
        if table_end > bytes.len() {
            return None;
        }
        for i in 0..count {
            let at = HEADER + i * ENTRY;
            let offset = u64::from_le_bytes(bytes.get(at..at + 8)?.try_into().ok()?) as usize;
            let length = u64::from_le_bytes(bytes.get(at + 8..at + 16)?.try_into().ok()?) as usize;
            if offset < table_end || length == 0 || offset.checked_add(length)? > bytes.len() {
                return None;
            }
        }
        Some(Self {
            bytes,
            width,
            height,
            fps,
            count,
        })
    }

    fn frame(&self, index: usize) -> &'a [u8] {
        let at = HEADER + (index % self.count) * ENTRY;
        let offset = u64::from_le_bytes(self.bytes[at..at + 8].try_into().unwrap()) as usize;
        let length = u64::from_le_bytes(self.bytes[at + 8..at + 16].try_into().unwrap()) as usize;
        &self.bytes[offset..offset + length]
    }
}

struct DecodedState {
    background: VideoBackground,
    started: Instant,
    index: usize,
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

thread_local! {
    static DECODED: RefCell<Option<DecodedState>> = const { RefCell::new(None) };
}

/// Decode at most one new frame and lend it to the renderer for this draw.
pub fn with_current_frame(draw: impl FnOnce(u32, u32, &[u8])) -> bool {
    let background = video_background();
    let Some(pack_bytes) = background.pack() else {
        DECODED.with(|slot| *slot.borrow_mut() = None);
        return false;
    };
    DECODED.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot
            .as_ref()
            .is_none_or(|state| state.background != background)
        {
            *slot = Some(DecodedState {
                background,
                started: Instant::now(),
                index: usize::MAX,
                width: 0,
                height: 0,
                pixels: Vec::new(),
            });
        }
        let Some(state) = slot.as_mut() else {
            return false;
        };
        let Some(pack) = FramePack::new(pack_bytes) else {
            log::warn!("ZenLauncher: invalid motion-background pack");
            VIDEO.store(0, Ordering::Relaxed);
            return false;
        };
        let index = (state.started.elapsed().as_secs_f32() * pack.fps as f32) as usize % pack.count;
        if state.index != index || state.width != pack.width || state.height != pack.height {
            let decoded = image::load_from_memory(pack.frame(index))
                .map(|image| image.to_rgba8())
                .map_err(|error| error.to_string());
            match decoded {
                Ok(image) => {
                    state.width = image.width();
                    state.height = image.height();
                    state.pixels = image.into_raw();
                    state.index = index;
                }
                Err(error) => {
                    log::warn!("ZenLauncher: cannot decode motion frame: {error}");
                    VIDEO.store(0, Ordering::Relaxed);
                    return false;
                }
            }
        }
        draw(state.width, state.height, &state.pixels);
        true
    })
}

fn samples(track: MusicTrack) -> Arc<Vec<f32>> {
    static NIGHT: OnceLock<Arc<Vec<f32>>> = OnceLock::new();
    static CRYSTAL: OnceLock<Arc<Vec<f32>>> = OnceLock::new();
    static AURORA: OnceLock<Arc<Vec<f32>>> = OnceLock::new();
    let cell = match track {
        MusicTrack::MidnightBlocks => &NIGHT,
        MusicTrack::CrystalLullaby => &CRYSTAL,
        MusicTrack::AuroraDreams => &AURORA,
    };
    cell.get_or_init(|| {
        Arc::new(
            track
                .pcm()
                .chunks_exact(2)
                .map(|bytes| f32::from(i16::from_le_bytes([bytes[0], bytes[1]])) / 32768.0)
                .collect(),
        )
    })
    .clone()
}

/// One native output and one looping, original ambient cue for the launcher.
pub struct MusicPlayer {
    audio: Option<Audio>,
    enabled: bool,
    track: MusicTrack,
    volume: u8,
    started: Option<Instant>,
}

impl MusicPlayer {
    pub fn new() -> Self {
        Self {
            audio: None,
            enabled: false,
            track: MusicTrack::MidnightBlocks,
            volume: 45,
            started: None,
        }
    }

    pub fn sync(&mut self, enabled: bool, track: MusicTrack, volume: u8) {
        let volume = volume.min(100);
        let changed = enabled != self.enabled || track != self.track || volume != self.volume;
        let was_active = self.enabled || self.started.is_some();
        self.enabled = enabled;
        self.track = track;
        self.volume = volume;
        if !enabled {
            self.started = None;
            if was_active && let Some(audio) = &mut self.audio {
                audio.stop_all();
            }
            return;
        }
        if !changed && self.started.is_some() {
            return;
        }
        if self.audio.is_none() {
            self.audio = Some(Audio::new(&ResourceSource::default()));
        }
        let Some(audio) = &mut self.audio else {
            return;
        };
        audio.stop_all();
        audio.master = 1.0;
        let gain = (volume as f32 / 100.0 * 0.72).clamp(0.0, 0.72);
        audio.play_samples(samples(track), 22_050, gain);
        self.started = Some(Instant::now());
    }

    pub fn tick(&mut self) {
        if !self.enabled {
            return;
        }
        if let Some(audio) = &mut self.audio {
            audio.tick(false, &Default::default());
            if self
                .started
                .is_some_and(|started| started.elapsed() >= Duration::from_secs(32))
            {
                audio.stop_all();
                audio.play_samples(
                    samples(self.track),
                    22_050,
                    (self.volume as f32 / 100.0 * 0.72).clamp(0.0, 0.72),
                );
                self.started = Some(Instant::now());
            }
        }
    }

    pub fn suspend(&mut self) {
        if let Some(audio) = &mut self.audio {
            audio.suspend_output();
        }
    }

    pub fn resume(&mut self) {
        if let Some(audio) = &mut self.audio {
            audio.resume_output();
        }
    }
}

impl Default for MusicPlayer {
    fn default() -> Self {
        Self::new()
    }
}
