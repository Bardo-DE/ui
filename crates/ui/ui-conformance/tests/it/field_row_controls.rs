//! A `FieldRow` with several controls: they sit on one line while they fit and the last wraps
//! under the others when the row is too narrow.

use dioxus::prelude::*;
use std::time::Duration;
use ui_components::components::controls::segmented::Tracking;
use ui_components::components::fields::field_row::{FieldRow, RowLayout};
use ui_components::prelude::*;
use ui_components::style::tokens::control_size::ControlSize;
use ui_harness::{Clock, Harness, HarnessConfig, Viewport};

const VIEW: Viewport = Viewport {
    width: 720,
    height: 240,
    scale_percent: 100,
};

/// The row at `width`, with three push buttons.
fn row(width: u32) -> impl Fn() -> Element {
    move || {
        rsx! {
            Ds { appearance: Appearance::default(), material: Material::Window,
                div { style: "width:{width}px",
                    FieldRow { label: "Protection", layout: RowLayout::Form,
                        Button { label: "Sign the message", size: ControlSize::Regular, onclick: |_| {} }
                        Button { label: "Encrypt the message", size: ControlSize::Regular, onclick: |_| {} }
                        Button { label: "More options", size: ControlSize::Regular, onclick: |_| {} }
                    }
                }
            }
        }
    }
}

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Wide() -> Element {
    row(700)()
}

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Narrow() -> Element {
    row(330)()
}

fn tops(app: fn() -> Element) -> Vec<f32> {
    let mut harness = Harness::new(app, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.advance(Duration::from_millis(100));
    (1..=3)
        .map(|n| {
            harness
                .rect(&format!(
                    ".ds-field-row-control > .ds-button:nth-child({n})"
                ))
                .expect("a control")
                .origin
                .y
                .0
        })
        .collect()
}

#[test]
fn the_controls_share_a_line_when_they_fit_and_wrap_when_they_do_not() {
    let wide = tops(Wide);
    assert!(
        wide.iter().all(|y| (y - wide[0]).abs() < 1.0),
        "one line at 700 px: {wide:?}"
    );
    let narrow = tops(Narrow);
    assert!(
        narrow[2] > narrow[0] + 10.0,
        "the last control wraps under the first at 330 px: {narrow:?}"
    );
}

/// A setting row narrower than its label and segmented control together, inside a card.
#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Crowded() -> Element {
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window,
            div { style: "width:300px",
                FieldRow { label: "Badge counts",
                    SegmentedControl {
                        label: "Badge counts",
                        choices: vec![
                            Choice::new(0u8, "Unread messages"),
                            Choice::new(1u8, "All new mail"),
                        ],
                        tracking: Tracking::SelectOne(1u8),
                        onchange: |_| {},
                    }
                }
            }
        }
    }
}

#[test]
fn a_control_that_does_not_fit_beside_its_label_goes_below_it_inside_the_row() {
    let mut harness = Harness::new(Crowded, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.advance(Duration::from_millis(100));
    let rect = |selector| harness.rect(selector).expect(selector);
    let row = rect(".ds-field-row");
    let label = rect(".ds-field-row-title");
    let control = rect(".ds-segmented");
    assert!(
        control.origin.y.0 >= label.origin.y.0 + label.size.height.0,
        "below the label: {control:?} {label:?}"
    );
    assert!(
        control.origin.x.0 >= row.origin.x.0
            && control.origin.x.0 + control.size.width.0 <= row.origin.x.0 + row.size.width.0,
        "inside the row: {control:?} {row:?}"
    );
}
