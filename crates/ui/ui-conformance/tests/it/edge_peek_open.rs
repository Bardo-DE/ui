//! An `EdgePeek` opened by a key is a layer: it takes the keyboard from the list behind it, so
//! Escape closes it, and gives it back.

use dioxus::prelude::*;
use std::time::Duration;
use ui_components::components::app::edge_peek::EdgePeek;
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
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window,
            div { style: "position:relative; height:380px",
                p { class: "open", "{open}" }
                div {
                    id: "list",
                    tabindex: "0",
                    onkeydown: move |event: KeyboardEvent| {
                        if event.key() == Key::Named(NamedKey::Enter) {
                            open.set(true);
                        }
                    },
                    "Messages"
                }
                EdgePeek {
                    label: "Sidebar",
                    pinned: false,
                    onpin: |()| {},
                    open: open(),
                    on_close: move |()| open.set(false),
                    "Places"
                }
            }
        }
    }
}

#[test]
fn escape_closes_a_sidebar_a_key_opened_and_the_list_has_the_keyboard_again() {
    let mut harness = Harness::new(App, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.send(Input::key(ShortcutKey::Tab));
    assert!(harness.focus_of("#list"), "{}", harness.html());
    harness.send(Input::key(ShortcutKey::Enter));
    harness.advance(Duration::from_millis(600));
    assert!(harness.focus_of(".ds-side"), "{}", harness.html());
    harness.send(Input::key(ShortcutKey::Escape));
    harness.advance(Duration::from_millis(600));
    assert_eq!(harness.text_of(".open").as_deref(), Some("false"));
    assert!(harness.focus_of("#list"), "{}", harness.html());
}

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn LongSidebar() -> Element {
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window, extent: RootExtent::Window,
            div { style: "display:grid; height:100%; grid-template-rows:minmax(0,1fr)",
                EdgePeek { label: "Sidebar", pinned: false, onpin: |()| {},
                    div { style: "height:2000px", "Places" }
                }
                div { id: "list", style: "position:absolute; top:0; left:200px; width:200px; height:100px", "Messages" }
            }
        }
    }
}

#[test]
fn a_long_hidden_sidebar_does_not_let_the_window_scroll() {
    let mut harness = Harness::new(
        LongSidebar,
        HarnessConfig::new(VIEW).with_clock(Clock::Virtual),
    );
    let side = harness.rect(".ds-side").expect("the sidebar is laid out");
    assert!(side.size.height.0 <= 400.0, "{side:?}");
    let before = harness.rect("#list").expect("the list is laid out");
    harness.send(Input::wheel(
        Point {
            x: Px(before.origin.x.0 + 20.0),
            y: Px(before.origin.y.0 + 20.0),
        },
        Px(0.0),
        Px(-300.0),
    ));
    harness.advance(Duration::from_millis(600));
    assert_eq!(harness.with_doc(|doc| doc.viewport_scroll().y), 0.0);
}
