//! The stylesheet the conformance pages draw with where they use the app-facing parts and the
//! Spaces together: the design system's, `ui-shell`'s and `ui-spaces`'.

use std::sync::LazyLock;
use ui_components::motion;
use ui_components::style::kit::{Kits, STYLE_KIT};

/// Every rule those kits draw with, in cascade order. Built once, on first use.
pub fn stylesheet() -> &'static str {
    static SHEET: LazyLock<String> = LazyLock::new(|| {
        Kits::of(&[
            &STYLE_KIT,
            &motion::kit::KIT,
            &ui_components::KIT,
            &ui_shell::KIT,
            &ui_spaces::KIT,
        ])
        .stylesheet()
    });
    SHEET.as_str()
}
