//! A pressable `Chip`: its face is a real button with `aria-pressed`, answers a click, Return
//! and Space, and its remove button (on any variant, not Person alone) removes without pressing.

use dioxus::prelude::*;
use std::time::Duration;
use ui_components::components::controls::chip::{Chip, ChipVariant};
use ui_components::components::controls::chip_dot::ChipDot;
use ui_components::prelude::*;
use ui_harness::{Clock, Harness, HarnessConfig, Input, Viewport};

const VIEW: Viewport = Viewport {
    width: 480,
    height: 240,
    scale_percent: 100,
};

const FACE: &str = ".ds-chip-press";
const REMOVE: &str = ".ds-chip-remove";

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn App() -> Element {
    let mut presses = use_signal(|| 0u32);
    let mut removed = use_signal(|| 0u32);
    let state = if presses() % 2 == 1 {
        Check::On
    } else {
        Check::Off
    };
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window,
            div { style: "padding:40px; display:flex; gap:12px",
                Chip {
                    variant: ChipVariant::Neutral,
                    text: "Work",
                    dot: ChipDot::Colour("#3366cc".to_owned()),
                    pressed: state,
                    onpress: move |_| presses += 1,
                    onremove: move |()| removed += 1,
                }
            }
            p { class: "probe-presses", "{presses}" }
            p { class: "probe-removed", "{removed}" }
        }
    }
}

fn harness() -> Harness {
    Harness::new(App, HarnessConfig::new(VIEW).with_clock(Clock::Virtual))
}

fn count(harness: &Harness, probe: &str) -> String {
    harness.text_of(probe).unwrap_or_default()
}

#[test]
fn a_pressable_chip_is_a_button_with_its_pressed_state_and_a_dot() {
    let harness = harness();
    assert_eq!(harness.count("span.ds-chip > button.ds-chip-press"), 1);
    assert_eq!(harness.attr(FACE, "aria-pressed").as_deref(), Some("false"));
    assert_eq!(harness.count("i.ds-chip-dot"), 1, "{}", harness.html());
}

#[test]
fn a_click_presses_the_chip_and_its_state_follows() {
    let mut harness = harness();
    let at = harness.centre(FACE).expect("the face is on screen");
    harness.send(Input::click(at));
    harness.advance(Duration::from_millis(50));
    assert_eq!(count(&harness, ".probe-presses"), "1");
    assert_eq!(harness.attr(FACE, "aria-pressed").as_deref(), Some("true"));
}

#[test]
fn return_and_space_press_the_focused_chip() {
    let mut harness = harness();
    harness.send(Input::key(ShortcutKey::Tab));
    assert!(harness.focus_of(FACE));
    harness.send(Input::key(ShortcutKey::Enter));
    assert_eq!(count(&harness, ".probe-presses"), "1");
    harness.send(Input::key(ShortcutKey::Space));
    assert_eq!(count(&harness, ".probe-presses"), "2");
}

#[test]
fn removing_a_chip_that_is_not_a_person_does_not_press_it() {
    let mut harness = harness();
    let at = harness.centre(REMOVE).expect("the remove button is shown");
    harness.send(Input::click(at));
    harness.advance(Duration::from_millis(50));
    assert_eq!(count(&harness, ".probe-removed"), "1");
    assert_eq!(count(&harness, ".probe-presses"), "0");
}

#[test]
fn return_on_the_focused_cross_removes_the_chip() {
    let mut harness = harness();
    harness.send(Input::key(ShortcutKey::Tab));
    harness.send(Input::key(ShortcutKey::Tab));
    assert!(harness.focus_of(REMOVE));
    harness.send(Input::key(ShortcutKey::Enter));
    assert_eq!(count(&harness, ".probe-removed"), "1");
    assert_eq!(count(&harness, ".probe-presses"), "0");
}

#[test]
fn a_press_on_the_chips_padding_presses_it() {
    let mut harness = harness();
    let chip = harness.rect("span.ds-chip").expect("the chip is on screen");
    let at = Point {
        x: Px(chip.origin.x.0 + 2.0),
        y: Px(chip.origin.y.0 + chip.size.height.0 / 2.0),
    };
    harness.send(Input::click(at));
    harness.advance(Duration::from_millis(50));
    assert_eq!(count(&harness, ".probe-presses"), "1");
}
