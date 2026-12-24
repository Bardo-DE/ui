//! The element that opened a floating surface, told to the host as the surface mounts.

use crate::host::document::use_document_host;
use crate::host::measure::{Anchor, MountedRef};
use dioxus::prelude::MountedData;
use std::rc::Rc;

/// Record, for the host, that `surface` gives the keyboard back to `anchor`'s element if it is
/// removed while it has it. An anchor that is a point or a rect names no element.
pub(crate) fn record_opener(surface: &MountedData, anchor: &Anchor) {
    if let Anchor::Mounted(MountedRef(opener)) = anchor {
        use_document_host()
            .focus()
            .hand_back()
            .record(surface, Rc::as_ref(opener));
    }
}
