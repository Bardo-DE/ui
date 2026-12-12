//! A Today tab on a real Blitz document (design/30 section 2.11): it carries its own id and pointer
//! hooks, and is dropped when its time is up.

use base_machine::time::clock::now;
use dioxus::prelude::*;
use std::time::Duration;
use ui_components::prelude::*;
use ui_harness::{Clock, Harness, HarnessConfig, Input, Viewport};
use ui_spaces::today_tabs::{TodayTab, TodayTabs};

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
fn Today() -> Element {
    let start = now();
    let mut hovered = use_signal(Vec::<String>::new);
    let tab = move |key: u8, title: &str, secs: u64| TodayTab {
        key,
        title: title.to_string(),
        leading: RowLeading::None,
        expires: start + Duration::from_secs(secs),
        common: Common {
            id: Some(format!("tab-{key}")),
            ..Common::default()
        },
        onpointerenter: Some(EventHandler::new(move |_: PointerEvent| {
            hovered.with_mut(|log| log.push(format!("enter:{key}")));
        })),
        onpointerleave: Some(EventHandler::new(move |_: PointerEvent| {
            hovered.with_mut(|log| log.push(format!("leave:{key}")));
        })),
    };
    let mut tabs = use_signal(move || vec![tab(1, "Keeps", 3 * 3600), tab(2, "Goes", 3)]);
    rsx! {
        Ds { sheet: Some(ui_spaces::stylesheet()), appearance: Appearance::default(), material: Material::Window,
            TodayTabs {
                label: "Today",
                tabs: tabs(),
                onpick: |_| {},
                onclose: move |key| tabs.with_mut(|tabs| tabs.retain(|tab| tab.key != key)),
                onexpire: move |key| tabs.with_mut(|tabs| tabs.retain(|tab| tab.key != key)),
            }
            p { class: "hovered", {hovered().join(",")} }
        }
    }
}

/// Each tab's own `common` reaches its row, and the pointer hooks the caller gave it hear the
/// pointer come and go for that tab alone.
#[test]
fn a_today_tab_carries_its_own_id_and_pointer_hooks() {
    let mut harness = Harness::new(Today, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.advance(ms(400));
    assert_eq!(harness.count("#tab-1.ds-row"), 1, "{}", harness.html());
    assert_eq!(harness.count("#tab-2.ds-row"), 1);
    assert_eq!(harness.text_of(".hovered").as_deref(), Some(""));
    let keeps = harness.centre("#tab-1").expect("the first tab");
    harness.send(Input::pointer_move(keeps));
    harness.advance(ms(50));
    assert_eq!(harness.text_of(".hovered").as_deref(), Some("enter:1"));
    let goes = harness.centre("#tab-2").expect("the second tab");
    harness.send(Input::pointer_move(goes));
    harness.advance(ms(50));
    assert_eq!(
        harness.text_of(".hovered").as_deref(),
        Some("enter:1,leave:1,enter:2")
    );
}

#[test]
fn a_today_tab_leaves_when_its_time_is_up() {
    let mut harness = Harness::new(Today, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.advance(ms(400));
    assert_eq!(harness.count(".ds-row"), 2);
    assert_eq!(
        harness
            .attr(".ds-row[*|data-shape=today-soon]", "aria-selected")
            .as_deref(),
        Some("false"),
        "the tab with seconds left is drawn quiet"
    );
    harness.advance(Duration::from_secs(4));
    harness.advance(ms(1000));
    assert_eq!(harness.count(".ds-row"), 1, "{}", harness.html());
}
