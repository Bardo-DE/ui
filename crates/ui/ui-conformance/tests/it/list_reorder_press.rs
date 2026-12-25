//! A row of a reorderable `List` dragged by its grip is moved, not pressed: letting go of it
//! clicks nothing, and the row still takes a press afterwards.

use dioxus::prelude::*;
use std::time::Duration;
use ui_components::prelude::*;
use ui_harness::{Clock, Harness, HarnessConfig, Input, Viewport};

const VIEW: Viewport = Viewport {
    width: 400,
    height: 400,
    scale_percent: 100,
};

const FIRST: &str = ".ds-list-item:nth-child(1)";
const THIRD: &str = ".ds-list-item:nth-child(3)";

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Page() -> Element {
    let mut order = use_signal(|| vec![0u8, 1, 2]);
    let mut pressed = use_signal(|| 0u32);
    let items: Vec<ListItem<u8>> = order()
        .into_iter()
        .map(|n| {
            ListItem::row(
                n,
                format!("Row {n}"),
                rsx! { Row { title: "Row {n}", onclick: move |_| pressed += 1 } },
            )
        })
        .collect();
    let words = order()
        .iter()
        .map(u8::to_string)
        .collect::<Vec<_>>()
        .join(",");
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window,
            div { style: "width:300px",
                List::<u8> {
                    label: "Spaces",
                    items,
                    onreorder: move |next| order.set(next),
                }
            }
            p { class: "order", "{words}" }
            p { class: "pressed", "{pressed}" }
        }
    }
}

#[test]
fn letting_go_of_a_dragged_row_clicks_nothing() {
    let mut harness = Harness::new(Page, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.advance(Duration::from_millis(600));
    let from = harness
        .centre(&format!("{FIRST} .ds-list-grip"))
        .expect("the grip");
    let to = harness.centre(THIRD).expect("the third row");
    harness.send(Input::pointer_down(from));
    harness.advance(Duration::from_millis(50));
    for step in [0.25, 0.5, 0.75, 1.0] {
        harness.send(Input::pointer_move(Point {
            x: from.x,
            y: Px(from.y.0 + (to.y.0 - from.y.0) * step),
        }));
        harness.advance(Duration::from_millis(50));
    }
    harness.send(Input::pointer_up(Point { x: from.x, y: to.y }));
    harness.advance(Duration::from_millis(600));
    assert_eq!(harness.text_of(".order").as_deref(), Some("1,2,0"));
    assert_eq!(harness.text_of(".pressed").as_deref(), Some("0"));
    let row = harness
        .centre(&format!("{FIRST} .ds-row-words"))
        .expect("a row");
    harness.send(Input::click(row));
    harness.advance(Duration::from_millis(100));
    assert_eq!(harness.text_of(".pressed").as_deref(), Some("1"));
}
