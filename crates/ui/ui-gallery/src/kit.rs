//! The kits the gallery draws with: the design system's, the app-facing parts' (`ui-shell`) and the
//! Spaces' (`ui-spaces`).

use std::sync::LazyLock;
use ui_components::motion;
use ui_components::style::kit::{Kits, STYLE_KIT};

/// Every kit the gallery's pages are drawn with.
pub fn kits() -> Kits {
    Kits::of(&[
        &STYLE_KIT,
        &motion::kit::KIT,
        &ui_components::KIT,
        &ui_shell::KIT,
        &ui_spaces::KIT,
    ])
}

/// Every rule the gallery's pages draw with, in cascade order. Built once, on first use.
pub fn stylesheet() -> &'static str {
    static SHEET: LazyLock<String> = LazyLock::new(|| kits().stylesheet());
    SHEET.as_str()
}
