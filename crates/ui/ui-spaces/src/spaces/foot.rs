//! The sidebar foot: [leading slot] [the Space dots] [New Space, unless hidden] [trailing slot].

use super::chord::SwitchChord;
use super::controller::SpacesHandle;
use crate::space_editor::dot::{DotFace, SpaceDot};
use dioxus::prelude::*;
use ui_components::components::controls::button::Button;
use ui_components::components::controls::button_model::{Bezel, ImagePosition};
use ui_components::host::narrow;
use ui_core::geometry::units::{Point, Px};
use ui_core::vocab::Shortcut;
use ui_style::icon::Icon;
use ui_style::scope::use_scope;
use ui_style::space::frame_vars::FrameVars;
use ui_style::space::look::SpaceLook;

/// The foot of a sidebar that has Spaces.
///
/// `leading` is the app's own (mailo puts Downloads there); `trailing` the app's (Settings, Hide
/// sidebar). The dots take the free width between; with one Space there is nothing to switch to,
/// so no dot and no dots group is drawn, and an empty gap keeps that width. Each Space is a small dot, as Dia draws
/// them (`DotFace::Foot`): the current one larger and in ink, the others faint ink; a Space's own
/// colours are its frame's, not the picker's. A right click on a dot is that Space's menu; a click switches, unless a part of a
/// Space's menu is open. `+` names a new Space over `new_payload`, added once it is named.
///
/// `new_space: false` leaves the `+` out, for a foot whose one menu holds New Space
/// (Dia's chevron, a pull-down `PopUpButton` in `trailing`). That menu's item asks for the Space itself:
/// `handle.begin_new(payload, at)`.
#[component]
pub fn SpacesFoot<P, R>(
    handle: SpacesHandle<P, R>,
    new_payload: Callback<(), P>,
    #[props(default)] chord: SwitchChord,
    #[props(default = true)] new_space: bool,
    #[props(default)] new_shortcut: Option<Shortcut>,
    #[props(default)] leading: Option<Element>,
    #[props(default)] trailing: Option<Element>,
) -> Element
where
    P: Clone + PartialEq + 'static,
    R: Clone + Default + PartialEq + 'static,
{
    let scheme = use_scope().scheme;
    let current = handle.current();
    let dots: Vec<_> = handle
        .spaces()
        .read()
        .list()
        .iter()
        .enumerate()
        .map(|(index, space)| (index, space.id, space.name.clone()))
        .collect();
    rsx! {
        div { class: "ds-spaces-foot",
            if let Some(leading) = leading {
                {leading}
            }
            if dots.len() < 2 {
                div { class: "ds-spaces-gap" }
            } else {
                div { class: "ds-spaces-dots", role: "group", "aria-label": "Spaces",
                    for (index, id, name) in dots {
                        span {
                            key: "{id.0}",
                            class: "ds-spaces-dot-hold",
                            "data-current": if id == current { "true" } else { "false" },
                            oncontextmenu: move |event: MouseEvent| {
                                event.prevent_default();
                                event.stop_propagation();
                                let at = event.client_coordinates();
                                handle.open_menu(id, Point { x: Px(narrow::f32_of(at.x)), y: Px(narrow::f32_of(at.y)) });
                            },
                            SpaceDot {
                                name,
                                face: DotFace::Foot,
                                frame: FrameVars::of(&SpaceLook::default(), scheme),
                                selection: id == current,
                                shortcut: chord.shortcut(index),
                                onclick: move |()| {
                                    let _ = handle.switch(id); // The switch is applied inside; what it returns is for callers that follow it.
                                },
                            }
                        }
                    }
                }
            }
            if new_space {
                Button {
                    bezel: Bezel::Toolbar,
                    image: ImagePosition::Only,
                    icon: Icon::Plus,
                    label: "New Space",
                    title: "New Space".to_owned(),
                    title_shortcut: new_shortcut,
                    onclick: move |press: ui_core::press::Press| {
                        handle.begin_new(new_payload.call(()), press.at);
                    },
                }
            }
            if let Some(trailing) = trailing {
                {trailing}
            }
        }
    }
}
