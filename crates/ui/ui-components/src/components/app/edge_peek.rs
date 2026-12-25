//! `EdgePeek`: a sidebar that may be hidden, and reveals itself at the window's edge (design/30
//! section 2.11, design/06-INTERACTIONS.md section 7).
//!
//! Pinned it is the sidebar in its column. Hidden, a 10 px strip on the left edge waits for the
//! pointer: after the `Label` profile's intent delay
//! ([`HoverIntent`](ui_motion::hover_intent::HoverIntent)) the sidebar floats over the content and
//! slides in from the left by a spring; when the pointer leaves it and the strip it slides back
//! out. A click on the strip pins it (`onpin`). The panel renders in place, not through the overlay
//! host, because it is the sidebar itself, so its children stay mounted whether it is pinned,
//! peeking or hidden.
//!
//! Where the window has no room for it (`Arrangement`), the application keeps it unpinned and
//! opens it over the content with `open`, from a button or a shortcut: it slides in as a peek
//! does and stays until `on_close` is asked for, by a press outside it or Escape inside it.

use crate::components::app::hover_open::use_hover_open;
use crate::root::common::Common;
use base_words::Word;
use dioxus::prelude::*;
use ui_motion::anim::Anim;
use ui_motion::hover_intent::HoverProfile;
use ui_motion::presence::spring::use_spring_presence;

/// Where the sidebar stands (`data-side`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Word)]
pub enum SideState {
    /// Pinned: in its column.
    Shown,
    /// Hidden, and nothing peeking.
    Hidden,
    /// Hidden, floating over the content while the pointer is at the edge.
    Peek,
}

/// What `data-side` says, from the sidebar's pin and whether the pointer has it out.
fn side_state(pinned: bool, peeking: bool) -> SideState {
    match (pinned, peeking) {
        (true, _) => SideState::Shown,
        (false, true) => SideState::Peek,
        (false, false) => SideState::Hidden,
    }
}

/// A sidebar that is `pinned` (`true`, in its column) or hidden with an edge that peeks it.
/// `onpin` hears a click on the edge strip. `label` names the sidebar; `common` goes on it.
#[component]
pub fn EdgePeek(
    label: String,
    pinned: bool,
    onpin: EventHandler<()>,
    #[props(default)] open: bool,
    #[props(default)] on_close: EventHandler<()>,
    #[props(default)] common: Common,
    children: Element,
) -> Element {
    let hover = use_hover_open(HoverProfile::Label);
    let peeking = hover.shown() || open;
    let wanted = if pinned { false } else { peeking };
    let slide = use_spring_presence(Some(wanted), None, Anim::SlideR);
    let side = match (side_state(pinned, peeking), slide.drawn()) {
        (SideState::Hidden, true) => SideState::Peek,
        (state, _) => state,
    };
    let class = common.class("ds-side");
    let data = common.data_attributes();
    let name = common.aria_label.clone().unwrap_or(label);
    rsx! {
        if !pinned {
            div {
                class: "ds-edge",
                "aria-hidden": "true",
                onpointerenter: move |_| hover.over(),
                onpointerleave: move |_| hover.out(),
                onclick: move |_| {
                    hover.reset();
                    onpin.call(());
                },
            }
        }
        if open && !pinned {
            div {
                class: "ds-edge-catch",
                "aria-hidden": "true",
                onpointerdown: move |event: PointerEvent| {
                    event.stop_propagation();
                    event.prevent_default();
                    on_close.call(());
                },
            }
        }
        nav {
            id: common.id.clone(),
            class,
            "aria-label": "{name}",
            "data-side": side.slug(),
            "data-drive": slide.drive(),
            style: (!pinned).then(|| slide.style()),
            onmounted: move |event| common.mounted(event),
            onpointerenter: move |_| hover.enter_card(),
            onpointerleave: move |_| hover.leave_card(),
            onkeydown: move |event: KeyboardEvent| {
                if open && !pinned && event.key() == Key::Named(NamedKey::Escape) {
                    event.prevent_default();
                    event.stop_propagation();
                    on_close.call(());
                }
            },
            ..data,
            {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{SideState, side_state};

    #[test]
    fn a_pinned_sidebar_is_shown_whatever_the_pointer_does() {
        // (pinned, pointer has it out, state)
        const CASES: &[(bool, bool, SideState)] = &[
            (true, true, SideState::Shown),
            (true, false, SideState::Shown),
            (false, true, SideState::Peek),
            (false, false, SideState::Hidden),
        ];
        for &(pinned, peeking, want) in CASES {
            assert_eq!(side_state(pinned, peeking), want);
        }
    }
}
