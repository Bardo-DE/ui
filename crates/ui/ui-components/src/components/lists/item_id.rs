//! The ids of a list's items, so that the element holding the keyboard can name the item the keys
//! rest on in `aria-activedescendant`: a screen reader follows that, not the focus, through a list.

use crate::components::lists::list::entry::SetPlace;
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

/// Where the item being drawn stands in its list, as it is now: `None` inside one that has said
/// so, and for an item of a list that does not count its items.
#[derive(Clone, Copy, PartialEq)]
struct ItemPlace(Option<Memo<Option<SetPlace>>>);

/// Gives `id`, and `place` in the set, to the row drawn in `children`. The row is the option a
/// screen reader reads, so it is the row that says them, not what the list wraps it in.
#[component]
pub(crate) fn Identified(
    id: String,
    #[props(default)] place: Option<SetPlace>,
    children: Element,
) -> Element {
    use_context_provider(|| ItemId(Some(id)));
    // Watched, not handed over once: an item arriving above moves it.
    let place = use_memo(use_reactive!(|place| place));
    use_context_provider(|| ItemPlace(Some(place)));
    children
}

/// Keeps an item's id from the rows it holds under it, which are not that item.
#[component]
pub(crate) fn Unidentified(children: Element) -> Element {
    use_context_provider(|| ItemId(None));
    use_context_provider(|| ItemPlace(None));
    children
}

/// The id the list gave the calling row, if a list did.
pub(crate) fn use_item_id() -> Option<String> {
    use_hook(|| try_consume_context::<ItemId>().and_then(|item| item.0))
}

/// Where the calling row stands in the list that drew it, if a list did and counts its items.
pub(crate) fn use_item_place() -> Option<SetPlace> {
    let place = use_hook(|| try_consume_context::<ItemPlace>().and_then(|item| item.0));
    place.and_then(|place| place())
}
