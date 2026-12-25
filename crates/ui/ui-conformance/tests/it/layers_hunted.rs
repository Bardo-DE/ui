//! Layers over a real Blitz document: the press that closes one reaches nothing under it, a menu
//! keeps Tab, a layer hung from a line is placed again when the window changes size, and it gives
//! the keyboard back to what had it, not to the line.

use dioxus::prelude::*;
use std::time::Duration;
use ui_blitz::Extent;
use ui_components::base::geometry::placement::{Align, Side};
use ui_components::components::app::edge_peek::EdgePeek;
use ui_components::host::measure::{Anchor, MountedRef};
use ui_components::prelude::*;
use ui_harness::{Clock, Harness, HarnessConfig, Input, Viewport};

const VIEW: Viewport = Viewport {
    width: 640,
    height: 400,
    scale_percent: 100,
};

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn started(app: fn() -> Element) -> Harness {
    let mut harness = Harness::new(app, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.advance(ms(400));
    harness
}

/// A button under an opened sidebar's catcher, or under an open popover's.
#[component]
fn Covered(sidebar: bool) -> Element {
    let mut open = use_signal(|| true);
    let mut pressed = use_signal(|| 0u32);
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window, extent: RootExtent::Viewport,
            p { class: "state", "{open} {pressed}" }
            button {
                style: "position:absolute; left:500px; top:300px; width:80px; height:30px",
                onclick: move |_| pressed += 1,
                "Under"
            }
            if sidebar {
                EdgePeek {
                    label: "Sidebar",
                    pinned: false,
                    onpin: |()| {},
                    open: open(),
                    on_close: move |()| open.set(false),
                    "Places"
                }
            } else if open() {
                Popover {
                    anchor: Anchor::Point(Point { x: Px(100.0), y: Px(100.0) }),
                    placement: Placement::new(Side::Bottom, Align::Start),
                    gap: Px(4.0),
                    onclose: move |()| open.set(false),
                    p { "Over" }
                }
            }
        }
    }
}

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn UnderSidebar() -> Element {
    rsx! { Covered { sidebar: true } }
}

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn UnderPopover() -> Element {
    rsx! { Covered { sidebar: false } }
}

#[test]
fn the_press_that_closes_a_layer_presses_nothing_under_it() {
    for app in [UnderSidebar, UnderPopover] {
        let mut harness = started(app);
        harness.send(Input::click(Point {
            x: Px(540.0),
            y: Px(315.0),
        }));
        harness.advance(ms(600));
        assert_eq!(harness.text_of(".state").as_deref(), Some("false 0"));
    }
}

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Choosing() -> Element {
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window, extent: RootExtent::Viewport,
            button { "Behind" }
            Menu::<usize> {
                placement: MenuPlacement::Bar,
                anchor: Anchor::Point(Point { x: Px(200.0), y: Px(100.0) }),
                items: vec![MenuItem::new(0, "Open"), MenuItem::new(1, "Quit")],
                onpick: |_| {},
                onclose: |()| {},
            }
        }
    }
}

#[test]
fn tab_with_nothing_highlighted_stays_in_the_menu() {
    let mut harness = started(Choosing);
    assert!(harness.focus_of(".ds-menu"), "{}", harness.html());
    harness.send(Input::key(ShortcutKey::Tab));
    harness.advance(ms(100));
    assert!(harness.focus_of(".ds-menu"), "{}", harness.html());
}

/// A panel hung from a line across the window, opened by Return in the list.
#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Hung() -> Element {
    let mut open = use_signal(|| false);
    let mut line = use_signal(|| None::<MountedRef>);
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window, extent: RootExtent::Window,
            div { tabindex: "-1", style: "height:100%",
                div {
                    style: "height:1px; width:100%",
                    onmounted: move |event| line.set(Some(MountedRef(event.data()))),
                }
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
            }
            if let (true, Some(anchor)) = (open(), line()) {
                Popover {
                    anchor: Anchor::Mounted(anchor),
                    anchor_role: AnchorRole::Place,
                    placement: Placement::new(Side::Bottom, Align::Center),
                    gap: Px(0.0),
                    onclose: move |()| open.set(false),
                    input { id: "query", style: "width:200px", onmounted: move |event| async move {
                        // Best-effort: the assertion below says whether it landed.
                        let _ = event.set_focus(true).await;
                    } }
                }
            }
        }
    }
}

fn centre_x(harness: &Harness) -> f32 {
    let panel = harness.rect(".ds-popover").expect("the panel");
    panel.origin.x.0 + panel.size.width.0 / 2.0
}

#[test]
fn a_panel_hung_from_a_line_follows_the_window_and_gives_the_keyboard_back() {
    let mut harness = started(Hung);
    harness.send(Input::key(ShortcutKey::Tab));
    harness.send(Input::key(ShortcutKey::Enter));
    harness.advance(ms(600));
    assert!(
        (centre_x(&harness) - 320.0).abs() < 2.0,
        "{}",
        harness.html()
    );
    harness.resize_window(Extent::new(1000, 400));
    harness.advance(ms(600));
    assert!(
        (centre_x(&harness) - 500.0).abs() < 2.0,
        "{}",
        harness.html()
    );
    harness.send(Input::key(ShortcutKey::Escape));
    harness.advance(ms(600));
    assert_eq!(harness.count("#query"), 0, "{}", harness.html());
    assert!(harness.focus_of("#list"), "{}", harness.html());
}

#[test]
fn a_press_outside_a_panel_gives_the_keyboard_back_to_what_opened_it() {
    let mut harness = started(Hung);
    harness.send(Input::key(ShortcutKey::Tab));
    harness.send(Input::key(ShortcutKey::Enter));
    harness.advance(ms(600));
    assert!(harness.focus_of("#query"), "{}", harness.html());
    harness.send(Input::click(Point {
        x: Px(600.0),
        y: Px(380.0),
    }));
    harness.advance(ms(600));
    assert_eq!(harness.count("#query"), 0, "{}", harness.html());
    assert!(harness.focus_of("#list"), "{}", harness.html());
}

/// A menu hung from an element, which a resize of the window leaves where it was.
#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Hanging() -> Element {
    let mut from = use_signal(|| None::<MountedRef>);
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window, extent: RootExtent::Window,
            button { onmounted: move |event| from.set(Some(MountedRef(event.data()))), "More" }
            if let Some(from) = from() {
                Menu::<usize> {
                    placement: MenuPlacement::Popup,
                    anchor: Anchor::Mounted(from),
                    items: vec![MenuItem::new(0, "Open"), MenuItem::new(1, "Quit")],
                    onpick: |_| {},
                    onclose: |()| {},
                }
            }
        }
    }
}

#[test]
fn a_menu_stands_through_a_resize_of_the_window() {
    let mut harness = started(Hanging);
    assert_eq!(harness.count(".ds-menu"), 1, "{}", harness.html());
    harness.resize_window(Extent::new(660, 400));
    harness.advance(ms(300));
    assert_eq!(harness.count(".ds-menu"), 1, "{}", harness.html());
}
