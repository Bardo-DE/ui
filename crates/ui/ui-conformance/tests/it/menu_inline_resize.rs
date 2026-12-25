//! A menu drawn in place hangs from nothing, so a window resize does not strand it: its rows
//! still pick.

use dioxus::prelude::*;
use std::time::Duration;
use ui_components::host::measure::Anchor;
use ui_components::host::resized::WindowResized;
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
    let resized = use_context_provider(WindowResized::new);
    let mut picked = use_signal(|| 0u32);
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window,
            button { class: "resize", style: "width:40px; height:20px", onclick: move |_| resized.bump() }
            p { class: "picked", "{picked}" }
            Menu::<u8> {
                placement: MenuPlacement::Popup,
                anchor: Anchor::Point(Point::default()),
                flow: Flow::Inline,
                items: vec![MenuItem::new(0, "Invoices")],
                onpick: move |_| picked += 1,
                onclose: |()| {},
            }
        }
    }
}

#[test]
fn an_inline_menu_still_picks_after_the_window_is_resized() {
    let mut harness = Harness::new(App, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.advance(Duration::from_millis(100));
    let resize = harness.centre(".resize").expect("the button");
    harness.send(Input::click(resize));
    harness.advance(Duration::from_millis(600));
    let item = harness
        .centre(".ds-menu-item .ds-menu-label")
        .unwrap_or_else(|| panic!("no menu:\n{}", harness.html()));
    harness.send(Input::click(item));
    harness.advance(Duration::from_millis(600));
    assert_eq!(harness.text_of(".picked").as_deref(), Some("1"));
}
