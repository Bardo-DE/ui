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

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Paged() -> Element {
    let mut cursor = use_signal(|| 0u32);
    let mut listed = use_signal(|| 20u32);
    let row = use_callback(|key: u32| rsx! { div { "Row {key}" } });
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window,
            div { style: "width:300px; height:200px; display:flex; flex-direction:column",
                VirtualList::<u32> {
                    label: "Mail",
                    keys: (0..listed()).collect::<Vec<u32>>(),
                    row,
                    height: RowHeight::Fixed(Px(20.0)),
                    cursor: Some(cursor()),
                    onselect: move |key| cursor.set(key),
                    near_end: |()| {},
                    total: Some(100),
                }
            }
            button { class: "arrive", style: "width:80px; height:20px", onclick: move |_| listed.set(100), "arrive" }
            button { class: "move", style: "width:80px; height:20px", onclick: move |_| cursor.set(5), "move" }
            p { class: "cursor", "{cursor}" }
        }
    }
}

/// What the cursor is once the rest of the list arrives, End having been pressed and then
/// `meanwhile` done.
fn cursor_after_end(meanwhile: impl FnOnce(&mut Harness)) -> Option<String> {
    let mut harness = Harness::new(Paged, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.send(Input::key(ShortcutKey::Tab));
    assert!(harness.focus_of(".ds-virtual-list"), "{}", harness.html());
    harness.send(Input::key(ShortcutKey::End));
    harness.advance(Duration::from_millis(50));
    meanwhile(&mut harness);
    click(&mut harness, ".arrive");
    harness.text_of(".cursor")
}

fn click(harness: &mut Harness, selector: &str) {
    let at = harness.centre(selector).expect("laid out");
    harness.send(Input::click(at));
    harness.advance(Duration::from_millis(100));
}

#[test]
fn a_pending_end_is_dropped_once_the_viewer_moves_on_or_no_page_comes() {
    assert_eq!(cursor_after_end(|_| {}).as_deref(), Some("99"));
    assert_eq!(
        cursor_after_end(|harness| click(harness, ".move")).as_deref(),
        Some("5"),
        "the cursor moved"
    );
    assert_eq!(
        cursor_after_end(|harness| click(harness, ".ds-virtual-list")).as_deref(),
        Some("0"),
        "the list was pressed"
    );
    assert_eq!(
        cursor_after_end(|harness| harness.advance(Duration::from_secs(11))).as_deref(),
        Some("0"),
        "the page never came"
    );
}
