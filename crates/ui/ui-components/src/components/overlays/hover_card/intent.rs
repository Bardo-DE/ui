//! Driving the hover-intent machine from a caller's own pointer hooks.
//!
//! [`HoverTarget`](super::HoverTarget) wraps what it hooks in an element of its own. A caller
//! that already has the pointer (a row's own pointer hooks, a Today item) keys the card on its
//! own events instead: [`use_hover_intent`] hands it the same hub and anchor book the target
//! uses, and [`HoverDriver::over`] files the anchor and feeds the machine in one call, so the
//! 500 ms wait, the 150 ms close and the 400 ms warm window are the hub's, not re-implemented.
//! The anchor may be [`HoverAnchor::Unplaced`]: with no layout (a server render, a host that
//! cannot measure) the card still opens, at the overlay's corner, or in place with
//! `flow: Flow::Inline`.

use super::{Anchors, use_anchors};
use crate::host::measure::MountedRef;
use crate::stack::hover_hub::{HoverHub, HoverKey, use_hover_hub};
use crate::stack::layer_stack::LayerStack;
use dioxus::prelude::*;
use ui_core::geometry::units::Rect;
use ui_motion::hover_intent::{HoverEvent, HoverProfile};

/// What a hook-keyed card is placed against.
#[derive(Debug, Clone, PartialEq)]
pub enum HoverAnchor {
    /// A rect the caller already knows: from its pointer event, or its own measurement.
    Rect(Rect),
    /// A mounted element, measured a frame after the pointer comes over it.
    Element(MountedRef),
    /// Nothing to place against: the card opens at the overlay's top-left corner (or in place,
    /// inline). Any rect filed earlier for the key is dropped, so a stale one cannot win.
    Unplaced,
}

/// The hover hub and its anchor book, for a caller keying cards on its own hooks. Copy: every
/// field is a handle.
#[derive(Clone, Copy)]
pub struct HoverDriver {
    hub: HoverHub,
    anchors: Anchors,
    stack: Option<Signal<LayerStack>>,
}

impl std::fmt::Debug for HoverDriver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HoverDriver")
            .field("hub", &self.hub)
            .finish_non_exhaustive()
    }
}

/// The enclosing `Ds`'s hover hub, with the anchor book every card places against.
#[must_use]
pub fn use_hover_intent() -> HoverDriver {
    HoverDriver {
        hub: use_hover_hub(),
        anchors: use_anchors(),
        stack: try_use_context::<Signal<LayerStack>>(),
    }
}

impl HoverDriver {
    /// The pointer came over `key`'s target, a hover interface waiting by `profile`, placed
    /// against `anchor`. While a peek, the palette or a menu is open no card opens (`S:1790`); a
    /// tooltip or a label still does, as on macOS.
    pub fn over(&self, key: HoverKey, profile: HoverProfile, anchor: HoverAnchor) {
        let suppressed = profile == HoverProfile::Card
            && self.stack.is_some_and(|stack| stack.peek().top().is_some());
        if suppressed {
            self.hub.feed(HoverEvent::OverSuppressed);
            return;
        }
        self.anchors.file(key.clone(), anchor);
        self.hub.feed(HoverEvent::Over((key, profile), profile));
    }

    /// File `anchor` under `key` without feeding the machine: a surface its caller shows itself
    /// still needs a place to stand.
    pub(crate) fn anchor(&self, key: HoverKey, anchor: HoverAnchor) {
        self.anchors.file(key, anchor);
    }

    /// Where `key`'s target was last measured, if it has been.
    pub(crate) fn anchor_of(&self, key: &HoverKey) -> Option<Rect> {
        self.anchors.of(key)
    }

    /// The element `key`'s target was filed by, if it was filed by one.
    pub(crate) fn element_of(&self, key: &HoverKey) -> Option<MountedRef> {
        self.anchors.element_of(key)
    }

    /// The pointer left the target: the card closes after 150 ms unless it comes back or
    /// enters the card.
    pub fn out(&self) {
        self.hub.feed(HoverEvent::Out);
    }

    /// A press in the list: the card goes at once, not warm (`S:1809`).
    pub fn press(&self) {
        self.hub.feed(HoverEvent::ClickInList);
    }

    /// The hub itself: which card is open, which is leaving, whether hover is warm.
    #[must_use]
    pub fn hub(&self) -> HoverHub {
        self.hub
    }
}
