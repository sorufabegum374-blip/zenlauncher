//! The launcher's backdrops: two arts that ship with the app, and the setting
//! that chooses between them (or the flat ground).
//!
//! Kept as raw RGB rows at 96x54 and included in the binary — 15.5 KB each, so
//! two arts cost less than one icon's PNG and there is no decode step at
//! startup: the pixels are already what the atlas upload wants. 96x54 is not a
//! picture to look at closely; it is a wash of light behind the plates, which
//! is what the ground is for. A player's own wallpaper comes later and at a
//! larger size, through the same upload.
//!
//! The arts are Zenox's own (painted for this launcher, not a photograph and
//! not anyone else's art), and they are listed here so a build can show what it
//! carries without opening the APK.

pub const W: u32 = 96;
pub const H: u32 = 54;

/// One of the two arts, decoded to RGBA (alpha 255), ready for `Ui::image`.
fn rgba(rgb: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(rgb.len() / 3 * 4);
    for pixel in rgb.chunks_exact(3) {
        out.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
    }
    out
}

/// A backdrop the launcher can draw under its plates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Backdrop {
    /// The flat theme ground.
    None,
    /// Violet and teal aurora ribbons on near-black.
    #[default]
    Aurora,
    /// Ember light rising from the lower left on charcoal.
    Forge,
}

impl Backdrop {
    /// Every choice, in the order a settings row lists them.
    pub const ALL: [Backdrop; 3] = [Backdrop::None, Backdrop::Aurora, Backdrop::Forge];

    pub fn label(self) -> &'static str {
        match self {
            Backdrop::None => "None",
            Backdrop::Aurora => "Aurora",
            Backdrop::Forge => "Forge",
        }
    }

    /// The atlas key the art is uploaded under, if this choice has one.
    pub fn key(self) -> Option<&'static str> {
        match self {
            Backdrop::None => None,
            Backdrop::Aurora => Some("zenox.backdrop.aurora"),
            Backdrop::Forge => Some("zenox.backdrop.forge"),
        }
    }

    /// The art's cached RGBA pixels, if this choice has one. This accessor runs each frame.
    pub fn rgba(self) -> Option<&'static [u8]> {
        static AURORA: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
        static FORGE: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
        match self {
            Backdrop::None => None,
            Backdrop::Aurora => Some(
                AURORA
                    .get_or_init(|| rgba(include_bytes!("backdrop/aurora.rgb")))
                    .as_slice(),
            ),
            Backdrop::Forge => Some(
                FORGE
                    .get_or_init(|| rgba(include_bytes!("backdrop/forge.rgb")))
                    .as_slice(),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_art_is_96_by_54_and_has_an_upload() {
        for choice in [Backdrop::Aurora, Backdrop::Forge] {
            let pixels = choice.rgba().expect("an art");
            assert_eq!(pixels.len(), (W * H * 4) as usize, "{choice:?}");
            assert!(pixels.chunks_exact(4).all(|p| p[3] == 255));
            assert!(choice.key().is_some());
        }
        assert!(Backdrop::None.rgba().is_none());
        assert_eq!(Backdrop::ALL.len(), 3);
        assert_eq!(Backdrop::default(), Backdrop::Aurora);
        let first = Backdrop::Aurora.rgba().unwrap();
        let second = Backdrop::Aurora.rgba().unwrap();
        assert_eq!(first.as_ptr(), second.as_ptr(), "backdrop pixels are cached");
    }
}
