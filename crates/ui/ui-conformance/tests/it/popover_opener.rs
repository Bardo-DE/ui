//! A popover opened by a button from the keyboard takes the keyboard, so one Escape closes it.

use dioxus::prelude::*;
use std::time::Duration;
use ui_components::base::geometry::placement::{Align, Side};
use ui_components::host::measure::{Anchor, MountedRef};
use ui_components::prelude::*;
use ui_harness::{Clock, Harness, HarnessConfig, Input, Viewport};

const VIEW: Viewport = Viewport {
    width: 640,
    height: 400,
    scale_percent: 100,
};

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn App() -> Element {
    let mut open = use_signal(|| false);
    let mut button = use_signal(|| None::<MountedRef>);
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window,
            div { style: "padding:40px; height:300px",
                Button {
                    common: Common { mounted: Some(EventHandler::new(move |event: MountedEvent| button.set(Some(MountedRef(event.data()))))), ..Common::default() },
                    label: "Downloads",
                    onclick: move |_| open.set(true),
                }
                p { "Below the button" }
            }
            if let (true, Some(anchor)) = (open(), button()) {
                Popover {
                    anchor: Anchor::Mounted(anchor),
                    placement: Placement::new(Side::Bottom, Align::Start),
                    gap: Px(4.0),
                    onclose: move |()| open.set(false),
                    p { class: "body", "Nothing downloaded yet" }
                }
            }
        }
    }
}

#[test]
fn one_escape_closes_a_popover_its_button_opened() {
    let mut harness = Harness::new(App, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.send(Input::key(ShortcutKey::Tab));
    harness.send(Input::key(ShortcutKey::Enter));
    harness.advance(Duration::from_millis(600));
    assert_eq!(harness.count(".body"), 1, "{}", harness.html());
    harness.send(Input::key(ShortcutKey::Escape));
    harness.advance(Duration::from_millis(600));
    assert_eq!(harness.count(".body"), 0, "{}", harness.html());
}
