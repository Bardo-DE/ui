//! The edge-peek sidebar on a real Blitz document (design/30 section 2.11): it reveals after the
//! pointer rests on its strip and hides when it leaves, and a click on the strip pins it.

use dioxus::prelude::*;
use std::time::Duration;
use ui_components::components::app::edge_peek::EdgePeek;
use ui_components::prelude::*;
use ui_harness::{Clock, Harness, HarnessConfig, Input, Viewport};

const VIEW: Viewport = Viewport {
    width: 400,
    height: 300,
    scale_percent: 100,
};

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Edge() -> Element {
    let mut pinned = use_signal(|| false);
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window,
            div { style: "position:relative;width:400px;height:300px",
                EdgePeek { label: "Sidebar", pinned: pinned(), onpin: move |()| pinned.set(true), "Inbox" }
            }
        }
    }
}

fn side(harness: &Harness) -> Option<String> {
    harness.attr("nav.ds-side", "data-side")
}

#[test]
fn the_edge_peeks_the_sidebar_after_a_rest_and_hides_it_on_leaving() {
    let mut harness = Harness::new(Edge, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.advance(ms(50));
    assert_eq!(side(&harness).as_deref(), Some("hidden"));
    let edge = Point {
        x: Px(4.0),
        y: Px(150.0),
    };
    harness.send(Input::pointer_move(edge));
    harness.advance(ms(30));
    assert_eq!(
        side(&harness).as_deref(),
        Some("hidden"),
        "not before the intent delay"
    );
    harness.advance(ms(200));
    assert_eq!(side(&harness).as_deref(), Some("peek"));
    harness.advance(ms(700));
    let style = harness.attr("nav.ds-side", "style").unwrap_or_default();
    assert!(style.contains("--present-p:1"), "in place: {style}");
    harness.send(Input::pointer_move(Point {
        x: Px(350.0),
        y: Px(150.0),
    }));
    harness.advance(ms(1000));
    assert_eq!(
        side(&harness).as_deref(),
        Some("hidden"),
        "gone once the pointer left"
    );
}

#[test]
fn a_click_on_the_strip_pins_the_sidebar() {
    let mut harness = Harness::new(Edge, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.advance(ms(50));
    harness.send(Input::click(Point {
        x: Px(4.0),
        y: Px(150.0),
    }));
    harness.advance(ms(100));
    assert_eq!(side(&harness).as_deref(), Some("shown"));
    assert_eq!(harness.count(".ds-edge"), 0, "no strip while pinned");
}
