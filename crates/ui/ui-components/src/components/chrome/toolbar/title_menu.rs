//! What a `Toolbar`'s title menu lists: the folders enclosing the one the title names, each a
//! glyph and a name, as menu rows.

use crate::components::menus::item::item::{MenuImage, MenuItem};
use crate::components::menus::item::text::ItemText;
use ui_core::vocab::Availability;
use ui_style::icon::Icon;

/// One folder of a path: a glyph and a name. A `Toolbar` title menu lists them (the folders
/// enclosing the one the title names).
#[derive(Debug, Clone, PartialEq)]
pub struct PathSegment {
    /// Its name.
    pub label: String,
    /// Its glyph.
    pub icon: Icon,
}

impl PathSegment {
    /// A segment named `label`, drawn with `icon`.
    pub fn new(label: impl Into<String>, icon: Icon) -> Self {
        PathSegment {
            label: label.into(),
            icon,
        }
    }
}

/// Menu rows for `segments`, each yielding its index in the whole path (`first` is the index of
/// the slice's first segment).
pub(crate) fn rows(segments: &[PathSegment], first: usize) -> Vec<MenuItem<usize>> {
    segments
        .iter()
        .enumerate()
        .map(|(at, segment)| MenuItem::Item {
            value: first + at,
            title: segment.label.clone(),
            image: Some(MenuImage::Icon(segment.icon)),
            key: None,
            hint: None,
            check: None,
            availability: Availability::Enabled,
            keep_open: false,
            text: ItemText::default(),
        })
        .collect()
}
