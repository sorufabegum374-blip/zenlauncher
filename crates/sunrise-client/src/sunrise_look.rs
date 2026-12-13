//! Sunrise's look, given to the engine's extension points at startup (docs/layers.md): the
//! windows' icon and the colours, sizes and fonts of the menus vanilla doesn't have
//! (`docs/design-system.md`).
//! Its own module so it can leave the engine crate as a pure file move, for the official
//! executable to call.
use sunrise_client_gameplay::theme;

/// Give the engine Zenox Launcher's look; call it once, before the first window opens.
pub(crate) fn give() {
    sunrise_client::window::set_icon_png(theme::ICON_PNG);
    // The colours, the type scale and the plates live beside the widgets they style
    // (`android_control_theme::install_zen_look`), which the launcher crate compiles too, so
    // that the launcher can apply its own look (upstream only the game's process did).
    sunrise_client::android_control_theme::install_zen_look();
}
