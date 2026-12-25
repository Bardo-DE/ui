//! The ids of a list's items, so that the element holding the keyboard can name the item the keys
//! rest on in `aria-activedescendant`: a screen reader follows that, not the focus, through a list.

use dioxus::prelude::*;
use std::fmt::Display;

/// The id the item being drawn is to take, `None` inside one that has taken it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ItemId(Option<String>);

/// A prefix for the ids of the calling component's items, no other component's.
pub(crate) fn use_items_id() -> String {
    use_hook(|| format!("ds-items-{}", ui_style::scope::next_instance_id()))
}

/// The id of the item `item` of the list whose ids start with `prefix`.
pub(crate) fn item_id(prefix: &str, item: impl Display) -> String {
    format!("{prefix}-{item}")
}

/// Gives `id` to the row drawn in `children`.
#[component]
pub(crate) fn Identified(id: String, children: Element) -> Element {
    use_context_provider(|| ItemId(Some(id)));
    children
}

/// Keeps an item's id from the rows it holds under it, which are not that item.
#[component]
pub(crate) fn Unidentified(children: Element) -> Element {
    use_context_provider(|| ItemId(None));
    children
}

/// The id the list gave the calling row, if a list did.
pub(crate) fn use_item_id() -> Option<String> {
    use_hook(|| try_consume_context::<ItemId>().and_then(|item| item.0))
}
