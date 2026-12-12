//! A floating card over a list of rows, on a real Blitz document. Blitz's hit test follows paint
//! order: a card over rows that are `position: relative` takes the pointer and the click, whether
//! it is `position: fixed` after the rows, `position: absolute` with a z-index before or after
//! them, or drawn through the UI kit's overlay host.

use dioxus::prelude::*;
use std::time::Duration;
use ui_components::prelude::*;
use ui_components::stack::host::OverlayId;
use ui_components::style::tokens::layer::ZLayer;
use ui_harness::{Clock, Harness, HarnessConfig, Input, Viewport};

const VIEW: Viewport = Viewport {
    width: 720,
    height: 480,
    scale_percent: 100,
};

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn centre(harness: &Harness, selector: &str) -> Point {
    harness
        .centre(selector)
        .unwrap_or_else(|| panic!("{selector} is not in the document:\n{}", harness.html()))
}

fn log(harness: &Harness) -> String {
    harness.text_of(".log").unwrap_or_default()
}

/// Where the floating card is drawn, and how.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Card {
    /// `position: fixed`, after the rows in the tree.
    FixedAfter,
    /// `position: fixed`, before the rows: the rows, positioned and later, paint over it.
    FixedBefore,
    /// `position: absolute; z-index: 5`, after the rows.
    RaisedAfter,
    /// `position: absolute; z-index: 5`, before the rows.
    RaisedBefore,
    /// Through the UI kit's overlay host, on the card layer, at the end of `.ds`.
    Overlay,
}

/// Eight 40 px rows, each `position: relative`, in a list that is itself `position: relative`
/// (as mailo's `.list-col` is), logging their entry and click.
#[component]
fn Rows(log: Signal<Vec<String>>) -> Element {
    rsx! {
        div { class: "list", style: "position:relative",
            for i in 0..8 {
                div {
                    key: "{i}",
                    class: "row r{i}",
                    style: "position:relative; height:40px",
                    onpointerenter: move |_| log.write().push(format!("enter r{i}")),
                    onclick: move |_| log.write().push(format!("click r{i}")),
                    "row {i}"
                }
            }
        }
    }
}

/// The rows and a 300 by 120 card at (40, 70), over rows 1 to 4, drawn as `card` says.
#[component]
fn Page(card: Card) -> Element {
    let mut log = use_signal(Vec::<String>::new);
    let overlays = use_overlays();
    let body = rsx! {
        div {
            class: "card",
            style: "width:300px; height:120px; background:white",
            onmouseenter: move |_| log.write().push("enter card".into()),
            button {
                class: "pin",
                onclick: move |_| log.write().push("click pin".into()),
                "Pin"
            }
        }
    };
    let floated = body.clone();
    use_effect(move || {
        if card == Card::Overlay {
            overlays.show(
                OverlayId(900),
                ZLayer::Card,
                rsx! {
                    div { class: "ds-overlay", "data-layer": "card",
                        div { class: "ds-popover", style: "left:40px; top:70px", {floated.clone()} }
                    }
                },
            );
        }
    });
    let fixed = rsx! {
        div { style: "position:fixed; left:40px; top:70px", {body.clone()} }
    };
    let raised = rsx! {
        div { style: "position:absolute; z-index:5; left:40px; top:70px", {body.clone()} }
    };
    rsx! {
        div { style: "position:relative; height:460px",
            if card == Card::FixedBefore {
                {fixed.clone()}
            }
            if card == Card::RaisedBefore {
                {raised.clone()}
            }
            Rows { log }
            if card == Card::FixedAfter {
                {fixed}
            }
            if card == Card::RaisedAfter {
                {raised}
            }
            p { class: "log", {log().join(",")} }
        }
    }
}

macro_rules! app {
    ($name:ident, $card:expr) => {
        #[allow(
            non_snake_case,
            reason = "a Dioxus component function is named in CamelCase"
        )]
        fn $name() -> Element {
            rsx! {
                Ds { appearance: Appearance::default(), material: Material::Window,
                    Page { card: $card }
                }
            }
        }
    };
}
app!(FixedAfterApp, Card::FixedAfter);
app!(FixedBeforeApp, Card::FixedBefore);
app!(RaisedAfterApp, Card::RaisedAfter);
app!(RaisedBeforeApp, Card::RaisedBefore);
app!(OverlayApp, Card::Overlay);

/// Point at the card where it covers row 3, then click its button (which covers row 1 or 2).
fn point_and_click(app: fn() -> Element) -> (Harness, Point) {
    let mut harness = Harness::new(app, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.advance(ms(50));
    let over_row = Point {
        x: Px(200.0),
        y: Px(150.0),
    };
    harness.send(Input::pointer_move(over_row));
    harness.advance(ms(30));
    let pin = centre(&harness, ".pin");
    harness.send(Input::click(pin));
    harness.advance(ms(30));
    (harness, over_row)
}

#[test]
fn a_card_over_positioned_rows_takes_the_pointer_and_the_click() {
    let cases: [(Card, fn() -> Element); 4] = [
        (Card::FixedAfter, FixedAfterApp),
        (Card::RaisedAfter, RaisedAfterApp),
        (Card::RaisedBefore, RaisedBeforeApp),
        (Card::Overlay, OverlayApp),
    ];
    for (card, app) in cases {
        let (harness, over_row) = point_and_click(app);
        assert!(
            harness.hits(over_row, ".card"),
            "{card:?}: {}",
            harness.html()
        );
        assert!(
            !harness.hits(over_row, ".r3"),
            "{card:?}: row 3 is under the card"
        );
        assert_eq!(log(&harness), "enter card,click pin", "{card:?}");
    }
}

#[test]
fn rows_later_in_the_tree_paint_over_an_earlier_fixed_card() {
    // CSS 2.1 Appendix E step 8: positioned boxes with `z-index: auto` paint in tree order, so
    // `position: relative` rows after a fixed card are above it, in a browser as in Blitz. A
    // floating surface belongs in the overlay host (or needs a z-index), never before the list.
    let (harness, over_row) = point_and_click(FixedBeforeApp);
    assert!(harness.hits(over_row, ".r3"));
    assert!(!harness.hits(over_row, ".card"));
}
