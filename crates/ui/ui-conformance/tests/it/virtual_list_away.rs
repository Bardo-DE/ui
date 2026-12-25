//! A `VirtualList` in the one part of a `SplitView` drawn alone: it is where it was when its part
//! is drawn again, and rows that come back leave it where it was too.

use dioxus::prelude::*;
use std::time::Duration;
use ui_components::components::chrome::split_view::model::{PaneAt, PaneSpec, SplitPane};
use ui_components::components::chrome::split_view::view::SplitView;
use ui_components::components::lists::virtual_list::{RowHeight, VirtualList};
use ui_components::prelude::*;
use ui_harness::{Clock, Harness, HarnessConfig, Input, Viewport};

const VIEW: Viewport = Viewport {
    width: 400,
    height: 400,
    scale_percent: 100,
};

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Panes() -> Element {
    let mut away = use_signal(|| false);
    let mut found = use_signal(|| true);
    let row = Callback::new(|key: u32| rsx! { p { class: "item", "{key}" } });
    let only = if away() {
        PaneAt::Rest
    } else {
        PaneAt::Pane(0)
    };
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window,
            div { style: "height:200px; width:300px",
                SplitView {
                    label: "Mail",
                    only: Some(only),
                    panes: vec![SplitPane::new(PaneSpec::SIDEBAR, rsx! {
                        if found() {
                            div { style: "height:200px; display:flex; flex-direction:column",
                                VirtualList::<u32> {
                                    label: "Rows",
                                    keys: (0..500).collect::<Vec<u32>>(),
                                    row,
                                    height: RowHeight::Fixed(Px(20.0)),
                                    cursor: Some(6),
                                }
                            }
                        }
                    })],
                    p { "Reader" }
                }
            }
            button { class: "away", onclick: move |_| away.toggle(), "away" }
            button { class: "found", onclick: move |_| found.toggle(), "found" }
        }
    }
}

fn click(harness: &mut Harness, selector: &str) {
    let at = harness.centre(selector).expect("laid out");
    harness.send(Input::click(at));
    harness.advance(Duration::from_millis(300));
}

fn offset(harness: &Harness) -> f64 {
    harness.with_doc(|doc| {
        let list = doc.query_selector(".ds-scroller").ok().flatten();
        list.and_then(|list| doc.get_node(list))
            .map_or(-1.0, |list| list.scroll_offset().y)
    })
}

#[test]
fn a_list_whose_part_was_away_is_where_it_was() {
    let mut harness = Harness::new(Panes, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.advance(Duration::from_millis(300));
    let at = harness.centre(".ds-virtual-list").expect("the list");
    harness.send(Input::wheel(at, Px(0.0), Px(-1000.0)));
    harness.advance(Duration::from_millis(600));
    let before = offset(&harness);
    assert!(before > 500.0, "scrolled to {before}");
    click(&mut harness, ".away");
    click(&mut harness, ".away");
    assert!(
        (offset(&harness) - before).abs() < 1.0,
        "at {}",
        offset(&harness)
    );
}

#[test]
fn a_list_drawn_again_with_its_cursor_in_view_stays_at_the_top() {
    let mut harness = Harness::new(Panes, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.advance(Duration::from_millis(300));
    assert!(offset(&harness).abs() < 1.0);
    click(&mut harness, ".found");
    click(&mut harness, ".found");
    assert!(offset(&harness).abs() < 1.0, "at {}", offset(&harness));
}
