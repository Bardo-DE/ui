//! The Space editor's and the Spaces views' component sheets, each placed in the `components`
//! section right after the sheet it followed when the components listed them
//! (`ui_style::kit::Sheet`), so the cascade is the one the stylesheet always had.

use ui_style::kit::Sheet;

/// The sheets, in cascade order.
pub(crate) const SHEETS: [Sheet; 2] = [
    Sheet {
        name: "space_editor",
        css: include_str!("space_editor/space_editor.css"),
        after: "scrubber",
    },
    Sheet {
        name: "spaces",
        css: include_str!("spaces/spaces.css"),
        after: "space_editor",
    },
];
