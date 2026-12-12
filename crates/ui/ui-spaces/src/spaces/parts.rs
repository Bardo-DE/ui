//! The part of a Space's menu that opens where the menu stood: its name.

use super::controller::SpacesHandle;
use dioxus::prelude::*;
use ui_components::components::fields::text_field::TextField;
use ui_components::components::fields::text_field_focus::FieldFocus;
use ui_components::components::overlays::popover::Popover;
use ui_components::focus::request::use_focus_request;
use ui_components::host::measure::Anchor;
use ui_components::root::common::Common;
use ui_core::geometry::placement::{Align, Placement, Side};
use ui_core::geometry::units::{Point, Px};
use ui_style::space::list::SpaceId;

/// Where a part stands: below and after the point its menu opened at, as the menu did.
pub(super) fn placed() -> Placement {
    Placement::new(Side::Bottom, Align::Start)
}

/// The Space's name in a field that takes the keyboard, selected so typing replaces it. Each
/// keystroke renames the Space; Return and a click outside close it, keeping the name, and
/// Escape closes it with the name it opened on put back.
///
/// A new Space ([`SpacesHandle::begin_new`]) is named here before it is in the list: Return
/// with a name adds it, and Escape or a click outside drops it.
#[component]
pub(super) fn RenamePart<P, R>(at: Point, space: SpaceId, handle: SpacesHandle<P, R>) -> Element
where
    P: Clone + PartialEq + 'static,
    R: Clone + Default + PartialEq + 'static,
{
    let focus = FieldFocus::Controlled(use_focus_request().with_select_all());
    let opened_on = use_hook(|| {
        handle
            .spaces()
            .peek()
            .get(space)
            .map_or_default(|space| space.name.clone())
    });
    let pending = handle.pending_as(space);
    let new = pending.is_some();
    let Some(name) = pending.map(|space| space.name).or_else(|| {
        handle
            .spaces()
            .read()
            .get(space)
            .map(|space| space.name.clone())
    }) else {
        return rsx! {};
    };
    rsx! {
        Popover {
            anchor: Anchor::Point(at),
            placement: placed(),
            gap: Px(2.0),
            common: Common { aria_label: Some("Rename Space".to_owned()), ..Common::default() },
            onclose: move |()| handle.close_menu(),
            div { class: "ds-space-part ds-space-rename",
                TextField {
                    label: "Space name",
                    value: name,
                    focus,
                    oninput: move |typed: String| {
                        if new {
                            handle.rename_pending(typed);
                        } else {
                            handle.change(space, |one| one.name = typed);
                        }
                    },
                    onkey: move |event: KeyboardEvent| {
                        match event.key() {
                            // A new Space is added with its name, never with none.
                            Key::Named(NamedKey::Enter) if new => {
                                event.prevent_default();
                                handle.keep_pending();
                            }
                            Key::Named(NamedKey::Enter) => {
                                event.prevent_default();
                                handle.close_menu();
                            }
                            Key::Named(NamedKey::Escape) => {
                                event.prevent_default();
                                event.stop_propagation();
                                if !new {
                                    let old = opened_on.clone();
                                    handle.change(space, move |one| one.name = old);
                                }
                                handle.close_menu();
                            }
                            _ => {}
                        }
                    },
                }
            }
        }
    }
}
