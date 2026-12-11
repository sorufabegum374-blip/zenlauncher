//! Sunrise's look, given to the engine's extension points at startup (docs/layers.md): the
//! windows' icon and the colours, sizes and fonts of the menus vanilla doesn't have
//! (`docs/design-system.md`).
//! Its own module so it can leave the engine crate as a pure file move, for the official
//! executable to call.
use sunrise_client::menu_style::{Fonts, MenuStyle, OverlayColours, SettingsColours, Sizes};
use sunrise_client_gameplay::theme;

/// ZenLauncher's accent family: mint on a deep blue-black page. Sunrise's violet stays untouched in
/// `sunrise-theme` (the game's own menus keep it); only the launcher's overlay look is set here.
const ACCENT: u32 = 0x2fd6a8;
const ACCENT_HI: u32 = 0x7cf0cf;
const PAGE: u32 = 0x080a10;
const INK: u32 = 0xf0f2f7;
const INK_SOFT: u32 = 0xc2c7d4;
const MUTED: u32 = 0x8d94a6;
const RULE: u32 = 0x1a1e29;
/// On the accent's face: near-black reads 12:1 on the mint, where white reads 1.9:1.
const ON_ACCENT: u32 = 0x06110d;

/// Give the engine ZenLauncher's look; call it once, before the first window opens.
pub(crate) fn give() {
    sunrise_client::window::set_icon_png(theme::ICON_PNG);
    let (blocks, dark) = (theme::BLOCKS_DARK, theme::DARK);
    sunrise_client::menu_style::install(MenuStyle {
        settings: SettingsColours {
            page: PAGE,
            ink: INK,
            ink_soft: INK_SOFT,
            muted: MUTED,
            outline: blocks.outline,
            accent: ACCENT,
            face: ACCENT,
            // The face's hover: the accent lifted toward white, so the button lights up rather
            // than changing hue.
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
        sizes: Sizes {
            // A phone's scale: the design system's web sizes (11-14 dp) were measured at a
            // desktop's distance; labels, body and captions go up one step.
            caption: 12.,
            label: 14.,
            ui: 15.,
            body: 16.,
            title: 26.,
            display: theme::DISPLAY.px,
            micro: 12.,
            radius: 10.,
            radius_plate: 14.,
            control_large: 44.,
        },
        fonts: Some(Fonts {
            regular: theme::fonts::GEIST_REGULAR,
            medium: theme::fonts::GEIST_MEDIUM,
            semibold: theme::fonts::GEIST_SEMIBOLD,
            mono: theme::fonts::GEIST_MONO,
        }),
    });
}
