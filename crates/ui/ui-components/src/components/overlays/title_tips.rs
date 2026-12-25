//! The port `Ds` lends every control so its `title` shows as a tooltip (design/30 section 2.5).
//!
//! The hub's pointer verbs and the tooltip's surface, which sit above `controls` and so are handed
//! down as context (see `content::title_tip`).

use crate::components::content::title_tip::TipPort;
use crate::components::overlays::hover_card::intent::{HoverAnchor, use_hover_intent};
use crate::components::overlays::tooltip::Tooltip;
use crate::stack::hover_hub::HoverKey;
use crate::stack::layer_stack::{LayerId, LayerStack};
use dioxus::prelude::*;
use ui_motion::hover_intent::HoverProfile;

/// The tip's surface: a hooked tooltip, keyed by the control's own key.
fn surface(text: String, key: HoverKey) -> Element {
    rsx! {
        Tooltip { text, hover_key: Some(key) }
    }
}

/// Provide the port to everything under the caller. Needs the hover hub and the layer stack
/// provided already.
///
/// The answer takes down a tip that is up or on its way: the root calls it on a key press, and it is called here when a layer opens, since what covers the control keeps the
/// pointer's leaving from ever being heard.
#[must_use]
pub fn use_title_tips_provider() -> Callback<()> {
    let driver = use_hover_intent();
    let over = use_callback(move |(key, element): (HoverKey, Option<_>)| {
        let anchor = element.map_or(HoverAnchor::Unplaced, HoverAnchor::Element);
        driver.over(key, HoverProfile::Tip, anchor);
    });
    let out = use_callback(move |()| driver.out());
    let press = use_callback(move |()| driver.press());
    let hide = use_callback(move |()| {
        // A hover card is left alone: a menu opened from inside one must not take it down.
        if !matches!(driver.hub().open(), Some((_, HoverProfile::Card))) {
            driver.press();
        }
    });
    let stack = use_context::<Signal<LayerStack>>();
    let mut top = use_hook(|| CopyValue::new(None::<LayerId>));
    use_effect(move || {
        let now = stack.read().top();
        if now != *top.peek() {
            top.set(now);
            if now.is_some() {
                hide.call(());
            }
        }
    });
    use_context_provider(|| TipPort {
        over,
        out,
        press,
        surface,
    });
    hide
}
