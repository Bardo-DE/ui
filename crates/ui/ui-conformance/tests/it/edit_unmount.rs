//! An edit surface that unmounts while a press on it is held lets go of the pointer: the moves
//! and the release that follow reach nothing.

use dioxus::prelude::*;
use std::time::Duration;
use ui_components::prelude::*;
use ui_harness::{Clock, Harness, HarnessConfig, Input, Viewport};

const VIEW: Viewport = Viewport {
    width: 480,
    height: 240,
    scale_percent: 100,
};

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn App() -> Element {
    let mut shown = use_signal(|| true);
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window,
            div {
                style: "padding:40px",
                onkeydown: move |_| shown.set(false),
                if shown() {
                    EditSurface { on_input: |_| {}, on_pointer: |_| {}, p { "Dear Ada" } }
                }
            }
        }
    }
}

#[test]
fn a_release_after_the_surface_is_gone_reaches_nothing() {
    let mut harness = Harness::new(App, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.advance(Duration::from_millis(50));
    let at = harness.centre(".ds-edit").expect("the surface is drawn");
    harness.send(Input::pointer_down(at));
    harness.send(Input::key(ShortcutKey::Escape));
    harness.advance(Duration::from_millis(50));
    assert_eq!(harness.count(".ds-edit"), 0, "{}", harness.html());
    let past = Point {
        x: Px(at.x.0 + 40.0),
        y: at.y,
    };
    harness.send(Input::pointer_move(past));
    harness.send(Input::pointer_up(past));
    harness.advance(Duration::from_millis(50));
}
