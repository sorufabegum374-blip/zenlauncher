//! Cryogenic bundle choices for FURUES' full-screen launcher wallpaper.
//!
//! The launcher plays each bundle's `background01.file` MP4 through Android MediaCodec. Tiny
//! RGB stills are used only for the settings tiles and while the first decoded frame is arriving.
//! The media files remain uncompressed APK assets so Android's `AssetManager.openFd` can feed the
//! extractor without copying roughly 56 MB into app-private storage.

/// The decoded wallpaper frame uploaded to the HUD atlas. Smaller than the source MP4; the
/// launcher's controls sit over it, and the source is intentionally sampled at a stable 16:9 size.
pub const FRAME_WIDTH: u32 = 384;
pub const FRAME_HEIGHT: u32 = 216;
pub const FRAME_BYTES: usize = FRAME_WIDTH as usize * FRAME_HEIGHT as usize * 4;

pub const PREVIEW_WIDTH: u32 = 160;
pub const PREVIEW_HEIGHT: u32 = 90;

fn rgba(rgb: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(rgb.len() / 3 * 4);
    for pixel in rgb.chunks_exact(3) {
        out.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
    }
    out
}

/// A full-MP4 Cryogenic wallpaper choice. `None` leaves FURUES' existing backdrop/live wall in
/// control; Yellow and Purple use the `background01` video from their respective Drive bundles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VideoWallpaper {
    #[default]
    None,
    Yellow,
    Purple,
}

impl VideoWallpaper {
    pub const ALL: [Self; 3] = [Self::None, Self::Yellow, Self::Purple];

    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "Off",
            Self::Yellow => "Yellow",
            Self::Purple => "Purple",
        }
    }

    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::None => "Keep current backdrop",
            Self::Yellow => "DESERT · 30 fps MP4",
            Self::Purple => "GALAXY · 60 fps MP4",
        }
    }

    /// The stable identifier understood by `VideoWallpaper.java`.
    pub const fn java_id(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Yellow => "yellow",
            Self::Purple => "purple",
        }
    }

    /// A small representative frame for the settings tile and decoder startup fallback.
    pub fn preview(self) -> Option<&'static [u8]> {
        static YELLOW: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
        static PURPLE: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
        match self {
            Self::None => None,
            Self::Yellow => Some(
                YELLOW
                    .get_or_init(|| rgba(include_bytes!("video_wallpaper/yellow-preview.rgb")))
                    .as_slice(),
            ),
            Self::Purple => Some(
                PURPLE
                    .get_or_init(|| rgba(include_bytes!("video_wallpaper/purple-preview.rgb")))
                    .as_slice(),
            ),
        }
    }

    pub const fn key(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Yellow => Some("furues.video-wallpaper.yellow"),
            Self::Purple => Some("furues.video-wallpaper.purple"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_bundle_presets_have_a_stable_android_id_and_preview() {
        for (choice, id) in [
            (VideoWallpaper::Yellow, "yellow"),
            (VideoWallpaper::Purple, "purple"),
        ] {
            let pixels = choice.preview().expect("video poster");
            assert_eq!(pixels.len(), (PREVIEW_WIDTH * PREVIEW_HEIGHT * 4) as usize);
            assert!(pixels.chunks_exact(4).all(|pixel| pixel[3] == 255));
            assert_eq!(choice.java_id(), id);
            assert!(choice.key().is_some());
        }
        assert_eq!(VideoWallpaper::None.java_id(), "none");
        assert!(VideoWallpaper::None.preview().is_none());
        assert_eq!(VideoWallpaper::ALL.len(), 3);
        assert_eq!(
            serde_json::to_string(&VideoWallpaper::Purple).unwrap(),
            "\"purple\""
        );
        assert_eq!(
            serde_json::from_str::<VideoWallpaper>("\"yellow\"").unwrap(),
            VideoWallpaper::Yellow
        );
    }
}
