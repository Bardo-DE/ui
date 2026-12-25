//! A control's `title` is a Mac tooltip (design/30 section 2.5): through the hover hub, after
//! the Tip delay cold (none by default, 1 s under `TipDelay::Standard`), at once while warm, gone on a press; one tip at most; and the wrapper it
//! needs changes nothing about the control's size or its neighbours' places.

use dioxus::prelude::*;
use std::time::Duration;
use ui_components::components::controls::button_model::{Bezel, ImagePosition};
use ui_components::components::controls::segmented::Tracking;
use ui_components::prelude::*;
use ui_components::style::tokens::control_size::ControlSize;
use ui_harness::{Clock, Harness, HarnessConfig, Input, Viewport};

const VIEW: Viewport = Viewport {
    width: 640,
    height: 400,
    scale_percent: 100,
};

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn icon(id: &'static str, title: Option<&str>, icon: Icon) -> Element {
    rsx! {
        Button {
            label: id,
            title: title.map(str::to_owned),
            bezel: Bezel::Toolbar,
            size: ControlSize::Large,
            image: ImagePosition::Only,
            icon: Some(IconSource::from(icon)),
            onclick: |_| {},
            common: Common { id: Some(id.to_owned()), ..Common::default() },
        }
    }
}

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Titled() -> Element {
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window, extent: RootExtent::Viewport,
            div { style: "position:absolute;left:100px;top:100px;display:flex;gap:8px",
                {icon("first", Some("Archive"), Icon::Archive)}
                {icon("second", Some("Reply"), Icon::Reply)}
            }
        }
    }
}

/// A segmented control with a hint for the whole group.
#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Group() -> Element {
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window, extent: RootExtent::Viewport,
            div { style: "position:absolute;left:100px;top:100px",
                SegmentedControl::<u8> {
                    label: "View",
                    title: Some("View Mode".to_owned()),
                    choices: Choice::pairs(vec![(0u8, "Day".to_owned()), (1, "Week".to_owned())]),
                    tracking: Tracking::SelectOne(0),
                    onchange: |_| {},
                    common: Common { id: Some("view".to_owned()), ..Common::default() },
                }
            }
        }
    }
}

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Slow() -> Element {
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window, extent: RootExtent::Viewport, tip_delay: TipDelay::Standard,
            div { style: "position:absolute;left:100px;top:100px;display:flex;gap:8px",
                {icon("first", Some("Archive"), Icon::Archive)}
                {icon("second", Some("Reply"), Icon::Reply)}
            }
        }
    }
}

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Doubled() -> Element {
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window, extent: RootExtent::Viewport,
            div { style: "position:absolute;left:100px;top:100px;display:flex;gap:8px",
                Tooltip { text: "Archive", {icon("first", Some("Also archive"), Icon::Archive)} }
            }
        }
    }
}

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Neutral() -> Element {
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window, extent: RootExtent::Viewport,
            div { style: "position:absolute;left:100px;top:100px;display:flex;gap:8px",
                {icon("wrapped-a", Some("Archive"), Icon::Archive)}
                {icon("wrapped-b", Some("Reply"), Icon::Reply)}
                {icon("wrapped-c", Some("Trash"), Icon::Trash)}
            }
            div { style: "position:absolute;left:100px;top:200px;display:flex;gap:8px",
                {icon("bare-a", None, Icon::Archive)}
                {icon("bare-b", None, Icon::Reply)}
                {icon("bare-c", None, Icon::Trash)}
            }
        }
    }
}

fn started(app: fn() -> Element) -> Harness {
    let mut harness = Harness::new(app, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.advance(ms(200));
    harness
}

fn tip_text(harness: &Harness) -> Option<String> {
    harness.text_of(".ds-tooltip")
}

#[test]
fn a_title_under_the_standard_tip_delay_waits_cold_shows_at_once_warm_and_hides_on_a_press() {
    let mut harness = started(Slow);
    assert_eq!(harness.count(".ds-tooltip"), 0);
    let first = harness.centre("#first").expect("first");
    harness.send(Input::pointer_move(first));
    harness.advance(ms(700));
    assert_eq!(harness.count(".ds-tooltip"), 0, "not before the delay");
    harness.advance(ms(500));
    assert_eq!(tip_text(&harness).as_deref(), Some("Archive"));
    // Over the neighbour while the hub is warm: its tip stands at once.
    let second = harness.centre("#second").expect("second");
    harness.send(Input::pointer_move(second));
    harness.advance(ms(50));
    assert_eq!(
        tip_text(&harness).as_deref(),
        Some("Reply"),
        "warm: at once"
    );
    // A press removes it, and it does not come back while the pointer rests.
    harness.send(Input::pointer_down(second));
    harness.advance(ms(300));
    assert_eq!(harness.count(".ds-tooltip"), 0, "hidden on press");
    harness.send(Input::pointer_up(second));
    harness.advance(ms(1500));
    assert_eq!(
        harness.count(".ds-tooltip"),
        0,
        "not again until the pointer moves on"
    );
}

#[test]
fn a_title_shows_at_once_by_default_and_hides_on_a_press() {
    let mut harness = started(Titled);
    let first = harness.centre("#first").expect("first");
    harness.send(Input::pointer_move(first));
    harness.advance(ms(50));
    assert_eq!(tip_text(&harness).as_deref(), Some("Archive"), "no wait");
    harness.send(Input::pointer_down(first));
    harness.advance(ms(300));
    assert_eq!(harness.count(".ds-tooltip"), 0, "hidden on press");
}

#[test]
fn a_titled_control_has_no_native_title_and_keeps_its_name() {
    let harness = started(Titled);
    assert_eq!(harness.attr("#first", "title"), None);
    assert_eq!(
        harness.attr("#first", "aria-label").as_deref(),
        Some("first")
    );
}

#[test]
fn a_control_inside_a_tooltip_shows_that_one_tip_only() {
    let mut harness = started(Doubled);
    assert_eq!(
        harness.attr("#first", "title"),
        None,
        "no native tip either"
    );
    let first = harness.centre("#first").expect("first");
    harness.send(Input::pointer_move(first));
    harness.advance(ms(1300));
    assert_eq!(harness.count(".ds-tooltip"), 1);
    assert_eq!(tip_text(&harness).as_deref(), Some("Archive"));
}

#[test]
fn wrapping_an_item_in_its_tip_changes_neither_its_size_nor_its_neighbours() {
    let harness = started(Neutral);
    for item in ["a", "b", "c"] {
        let wrapped = harness.rect(&format!("#wrapped-{item}")).expect("wrapped");
        let bare = harness.rect(&format!("#bare-{item}")).expect("bare");
        assert_eq!(wrapped.size, bare.size, "{item}: size");
        assert_eq!(
            wrapped.origin.x, bare.origin.x,
            "{item}: place along the row"
        );
        assert_eq!(
            wrapped.origin.y.0 + 100.0,
            bare.origin.y.0 + 0.0,
            "{item}: place across the row"
        );
    }
}

#[test]
fn a_segmented_controls_title_is_one_tip_for_the_group_and_its_name_stays_whole() {
    let mut harness = started(Group);
    assert_eq!(harness.count(".ds-tooltip"), 0);
    assert_eq!(harness.attr("#view", "title"), None, "no native tip");
    assert_eq!(harness.attr("#view", "aria-label").as_deref(), Some("View"));
    assert_eq!(
        harness.attr("#view", "aria-description").as_deref(),
        Some("View Mode")
    );
    let day = harness
        .centre("#view .ds-segmented-segment:nth-of-type(1)")
        .expect("a segment");
    harness.send(Input::pointer_move(day));
    harness.advance(ms(50));
    assert_eq!(harness.count(".ds-tooltip"), 1);
    assert_eq!(tip_text(&harness).as_deref(), Some("View Mode"));
    harness.send(Input::pointer_down(day));
    harness.advance(ms(300));
    assert_eq!(harness.count(".ds-tooltip"), 0, "hidden on press");
}

/// A titled button that leaves its place, or arrives at (200, 100), on its own.
#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Shifting() -> Element {
    let mut late = use_signal(|| false);
    use_future(move || async move {
        base_machine::time::clock::sleep(ms(1000)).await;
        late.set(true);
    });
    let (first, second) = if late() { (400, 200) } else { (100, 500) };
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window, extent: RootExtent::Viewport,
            div { style: "position:absolute;left:{first}px;top:100px", {icon("first", Some("Archive"), Icon::Archive)} }
            div { style: "position:absolute;left:{second}px;top:100px", {icon("second", Some("Reply"), Icon::Reply)} }
        }
    }
}

#[test]
fn a_tip_goes_when_its_control_moves_and_none_opens_under_a_resting_pointer() {
    let mut harness = started(Shifting);
    let first = harness.centre("#first").expect("first");
    harness.send(Input::pointer_move(first));
    harness.advance(ms(100));
    assert_eq!(tip_text(&harness).as_deref(), Some("Archive"));
    harness.advance(ms(1500));
    assert_eq!(tip_text(&harness), None, "its control has moved away");

    let mut harness = started(Shifting);
    let rest = Point {
        x: Px(216.0),
        y: Px(116.0),
    };
    harness.send(Input::pointer_move(rest));
    harness.advance(ms(1500));
    // The replay a host sends once the layout has changed under the pointer.
    harness.send(Input::pointer_move(rest));
    harness.advance(ms(200));
    assert_eq!(tip_text(&harness), None, "the pointer never came to it");
}
