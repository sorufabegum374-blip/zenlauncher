//! ZenLauncher's look, given to the engine's extension points at startup (docs/layers.md): the
//! windows' icon and the colours, sizes and fonts of the menus vanilla doesn't have
//! (`docs/design-system.md`).
//! Its own module so it can leave the engine crate as a pure file move, for the official
//! executable to call.
//!
//! ZenLauncher's take on the design: the same system, tuned for a phone. The accent is a mint
//! ("zen") rather than Horizon's violet, the page is a deeper blue-black so the ambient wash reads
//! as depth instead of tint, the corners are rounder, and the type scale is half a step larger
//! with more room between lines — 12–14 dp labels at 1.5 are legible on a tablet and cramped on a
//! 6-inch screen at arm's length. Nothing here changes layout: it sets the values every menu
//! already reads.
use horizon_client::menu_style::{Fonts, MenuStyle, OverlayColours, SettingsColours, Sizes};
use horizon_theme as theme;
use std::sync::OnceLock;

/// ZenLauncher's accent family: mint on a deep blue-black page. `0x9a86ff` (the violet every
/// palette above carries) is Horizon's own accent and stays untouched in `horizon-theme`, so the
/// game's own screens and every other consumer keep their colours; only the launcher's overlay
/// look is set here.
const ACCENT: u32 = 0x2fd6a8;
/// The same accent, lightened for the hover/edge highlight (`lit`, `lit_edge`).
const ACCENT_HI: u32 = 0x7cf0cf;
const PAGE: u32 = 0x080a10;
const INK: u32 = 0xf0f2f7;
const INK_SOFT: u32 = 0xc2c7d4;
const MUTED: u32 = 0x8d94a6;
const RULE: u32 = 0x1a1e29;
/// On the accent's face: near-black reads 12:1 on the mint, where white reads 1.9:1.
const ON_ACCENT: u32 = 0x06110d;

/// Set once from [`give`], read by [`sizes`] so the widget code keeps its one accessor.
static SIZES: OnceLock<Sizes> = OnceLock::new();

/// Give the engine ZenLauncher's look; call it once, before the first window opens.
pub(crate) fn give() {
    horizon_client::window::set_icon_png(theme::ICON_PNG);
    // Only the blocks palette is read here: the overlay colours are the launcher's own.
    let blocks = theme::BLOCKS_DARK;
    let sizes = Sizes {
        // A phone's small text: 11 dp captions and 12 dp micro-labels are the floor for legibility
        // on a 60 Hz LCD a hand's length away, and the design system's own web sizes (11–14) were
        // measured on a desktop. Labels and body go up one step; the display stays, or the top
        // bar's lockup would overflow a 360 dp screen.
        caption: 12.,
        label: 14.,
        ui: 15.,
        body: 16.,
        title: 26.,
        display: theme::DISPLAY.px,
        micro: 12.,
        // Rounder plates and buttons, the same 4 dp progression.
        radius: 10.,
        radius_plate: 14.,
        control_large: 44.,
        // Room between lines: 1.5 leaves 14 dp text touching when it wraps in a card.
    };
    let _ = SIZES.set(sizes);
    horizon_client::menu_style::install(MenuStyle {
        settings: SettingsColours {
            page: PAGE,
            ink: INK,
            ink_soft: INK_SOFT,
            muted: MUTED,
            outline: blocks.outline,
            accent: ACCENT,
            face: ACCENT,
            // The face's hover: the accent lifted toward white, so the button lights up rather than
            // changing hue.
            face_hover: ACCENT_HI,
            success: blocks.success,
            warn: blocks.warn,
            danger: blocks.danger,
        },
        overlay: OverlayColours {
            page: PAGE,
            backdrop_muted: theme::BACKDROP_MUTED,
            ink: INK,
            ink_soft: INK_SOFT,
            rule: RULE,
            accent: ACCENT,
            on_accent: ON_ACCENT,
            lit: ACCENT,
            lit_edge: ACCENT_HI,
        },
        sizes,
        fonts: Some(Fonts {
            regular: theme::fonts::GEIST_REGULAR,
            medium: theme::fonts::GEIST_MEDIUM,
            semibold: theme::fonts::GEIST_SEMIBOLD,
            mono: theme::fonts::GEIST_MONO,
        }),
    });
}

/// The sizes [`give`] installed, for the code that needs the scale before the first window.
pub(crate) fn sizes() -> Option<Sizes> {
    SIZES.get().copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The accent's own text must be readable on the accent face, and the ink on the page.
    #[test]
    fn colours_are_readable() {
        let luma = |c: u32| {
            let ch = |v: u32| {
                let s = (v & 0xFF) as f32 / 255.;
                if s <= 0.03928 {
                    s / 12.92
                } else {
                    ((s + 0.055) / 1.055).powf(2.4)
                }
            };
            let (r, g, b) = (ch(c >> 16), ch(c >> 8), ch(c));
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let ratio = |a: u32, b: u32| {
            let (x, y) = (luma(a), luma(b));
            let (hi, lo) = if x > y { (x, y) } else { (y, x) };
            (hi + 0.05) / (lo + 0.05)
        };
        assert!(ratio(ON_ACCENT, ACCENT) >= 7., "on_accent on accent");
        assert!(ratio(INK, PAGE) >= 7., "ink on page");
        assert!(ratio(MUTED, PAGE) >= 4.5, "muted on page");
        assert!(ratio(ACCENT, PAGE) >= 4.5, "accent as text on page");
    }
}
