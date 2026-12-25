//! A key a `VirtualList` answers goes no further, so what holds the list does not act on it too;
//! a key held with a modifier is left to it.

use dioxus::prelude::*;
use std::time::Duration;
use ui_components::components::lists::virtual_list::{RowHeight, VirtualList};
use ui_components::prelude::*;
use ui_harness::{Clock, Harness, HarnessConfig, Input, Viewport};

const VIEW: Viewport = Viewport {
    width: 320,
    height: 240,
    scale_percent: 100,
};

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn App() -> Element {
    let mut cursor = use_signal(|| 0u32);
    let mut heard = use_signal(|| 0u32);
    let row = use_callback(|key: u32| rsx! { div { "Row {key}" } });
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window,
            div {
                style: "width:300px; height:200px; display:flex; flex-direction:column",
                onkeydown: move |_| heard += 1,
                VirtualList::<u32> {
                    label: "Mail",
                    keys: (0..50).collect::<Vec<u32>>(),
                    row,
                    height: RowHeight::Fixed(Px(20.0)),
                    cursor: Some(cursor()),
                    onselect: move |key| cursor.set(key),
                }
            }
            p { class: "cursor", "{cursor}" }
            p { class: "heard", "{heard}" }
        }
    }
}

#[test]
fn an_arrow_moves_one_row_and_is_heard_no_further() {
    let mut harness = Harness::new(App, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.send(Input::key(ShortcutKey::Tab));
    assert!(harness.focus_of(".ds-virtual-list"), "{}", harness.html());
    let before = harness.text_of(".heard");
    harness.send(Input::key(ShortcutKey::Down));
    harness.advance(Duration::from_millis(50));
    assert_eq!(harness.text_of(".cursor").as_deref(), Some("1"));
    assert_eq!(harness.text_of(".heard"), before);
    harness.send(Input::chord(&[ShortcutKey::Shift], ShortcutKey::Down));
    harness.advance(Duration::from_millis(50));
    assert_eq!(harness.text_of(".cursor").as_deref(), Some("1"));
    assert_ne!(harness.text_of(".heard"), before);
}

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Unselectable() -> Element {
    let mut heard = use_signal(|| 0u32);
    let row = use_callback(|key: u32| rsx! { div { "Row {key}" } });
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window,
            div {
                style: "width:300px; height:200px; display:flex; flex-direction:column",
                onkeydown: move |_| heard += 1,
                VirtualList::<u32> {
                    label: "Mail",
                    keys: (0..50).collect::<Vec<u32>>(),
                    row,
                    height: RowHeight::Fixed(Px(20.0)),
                }
            }
            p { class: "heard", "{heard}" }
        }
    }
}

#[test]
fn a_list_that_selects_nothing_leaves_the_arrows_to_what_holds_it() {
    let mut harness = Harness::new(
        Unselectable,
        HarnessConfig::new(VIEW).with_clock(Clock::Virtual),
    );
    harness.send(Input::key(ShortcutKey::Tab));
    assert!(harness.focus_of(".ds-virtual-list"), "{}", harness.html());
    let before = harness.text_of(".heard");
    harness.send(Input::key(ShortcutKey::Down));
    harness.advance(Duration::from_millis(50));
    assert_ne!(harness.text_of(".heard"), before);
}
