//! A toast with a button of the consumer's own (design/30 section 2.9), on a real Blitz document:
//! the button carries its words, pressing it calls the push's handler once and dismisses the
//! toast, a toast left to its hold never calls it, and a later push replaces both the button and
//! its handler.

use dioxus::prelude::*;
use std::time::Duration;
use ui_components::prelude::*;
use ui_components::stack::toast_hub::{ToastAction, UndoToken};
use ui_harness::{Clock, Harness, HarnessConfig, Input, Viewport};

const VIEW: Viewport = Viewport {
    width: 800,
    height: 500,
    scale_percent: 100,
};

static PRESSED: GlobalSignal<Vec<String>> = Signal::global(Vec::new);

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Page() -> Element {
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window, extent: RootExtent::Viewport,
            Pusher {}
        }
    }
}

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Dark() -> Element {
    rsx! {
        Ds { appearance: Appearance { theme: Theme::Dark, ..Appearance::default() }, material: Material::Window, extent: RootExtent::Viewport,
            Pusher {}
        }
    }
}

#[component]
fn Pusher() -> Element {
    let toasts = use_toasts();
    rsx! {
        Button {
            label: "Send",
            common: Common { id: Some("send".to_string()), ..Common::default() },
            onclick: move |_| toasts.push_action(
                "Sent to Travel".into(),
                ToastAction::new("View").with_icon(Icon::ArrowRight),
                EventHandler::new(|()| PRESSED.write().push("view".to_string())),
            ),
        }
        Button {
            label: "Archive",
            common: Common { id: Some("archive".to_string()), ..Common::default() },
            onclick: move |_| toasts.push_undoable(
                "Archived".into(),
                UndoToken(3),
                EventHandler::new(|token: UndoToken| PRESSED.write().push(format!("undo:{}", token.0))),
            ),
        }
    }
}

fn pushed(button: &str) -> Harness {
    let mut harness = Harness::new(Page, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.within(|| PRESSED.write().clear());
    let at = harness.centre(button).expect("the button");
    harness.send(Input::click(at));
    harness.advance(ms(400));
    harness
}

fn pressed(harness: &mut Harness) -> Vec<String> {
    harness.within(|| PRESSED.peek().clone())
}

#[test]
fn the_button_carries_the_consumers_words_and_pressing_it_calls_its_handler_once() {
    let mut harness = pushed("#send");
    assert_eq!(
        harness.text_of(".ds-toast-action").as_deref(),
        Some("View"),
        "the action is the consumer's, not Undo"
    );
    assert_eq!(
        harness.count(".ds-toast-action .ds-ic"),
        1,
        "with its glyph"
    );
    let action = harness.centre(".ds-toast-action").expect("the action");
    harness.send(Input::click(action));
    harness.advance(ms(20));
    assert_eq!(pressed(&mut harness), ["view"]);
    assert_eq!(
        harness.attr(".ds-toast", "data-presence").as_deref(),
        Some("leaving"),
        "pressing it dismisses the toast"
    );
    harness.advance(ms(400));
    assert_eq!(harness.count(".ds-toast"), 0);
    assert_eq!(pressed(&mut harness), ["view"], "and it ran once");
}

#[test]
fn a_toast_left_to_its_hold_never_calls_its_handler() {
    let mut harness = pushed("#send");
    // Past the 5 s hold and the slide out.
    harness.advance(ms(6000));
    assert_eq!(harness.count(".ds-toast"), 0, "the hold ran out");
    assert_eq!(pressed(&mut harness), Vec::<String>::new());
}

#[test]
fn a_later_push_replaces_the_button_and_its_handler() {
    let mut harness = pushed("#send");
    let archive = harness.centre("#archive").expect("the second button");
    harness.send(Input::click(archive));
    harness.advance(ms(400));
    assert_eq!(harness.text_of(".ds-toast-action").as_deref(), Some("Undo"));
    let action = harness.centre(".ds-toast-action").expect("the action");
    harness.send(Input::click(action));
    harness.advance(ms(20));
    assert_eq!(
        pressed(&mut harness),
        ["undo:3"],
        "the undo ran; the first push's handler is gone"
    );
}

/// Each scheme's picture paints.
#[test]
fn the_action_toast_paints_in_both_schemes() {
    for (app, scheme) in [(Page as fn() -> Element, "light"), (Dark, "dark")] {
        let mut harness = Harness::new(app, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
        let at = harness.centre("#send").expect("the button");
        harness.send(Input::click(at));
        harness.advance(ms(400));
        let shot = harness.render().expect("renders");
        assert_eq!(shot.width(), VIEW.width, "{scheme}");
    }
}

/// A sheet whose Delete closes it and offers the thing back, the handler the page's own.
#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Deleting() -> Element {
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window, extent: RootExtent::Viewport,
            DeleteSheet {}
        }
    }
}

#[component]
fn DeleteSheet() -> Element {
    let toasts = use_toasts();
    let mut open = use_signal(|| true);
    let restore = use_callback(|()| PRESSED.write().push("restored".to_string()));
    rsx! {
        if open() {
            Sheet { label: "Edit View".to_owned(), onclose: move |()| open.set(false),
                Button {
                    label: "Delete",
                    common: Common { id: Some("delete".to_string()), ..Common::default() },
                    onclick: move |_| {
                        open.set(false);
                        toasts.push_action(
                            "View deleted".into(),
                            ToastAction::new("Undo"),
                            EventHandler::new(move |()| restore.call(())),
                        );
                    },
                }
            }
        }
    }
}

#[test]
fn an_action_offered_as_a_sheet_closes_runs_when_pressed() {
    let mut harness = Harness::new(
        Deleting,
        HarnessConfig::new(VIEW).with_clock(Clock::Virtual),
    );
    harness.within(|| PRESSED.write().clear());
    harness.advance(ms(600));
    let delete = harness.centre("#delete").expect("the sheet's button");
    harness.send(Input::click(delete));
    harness.advance(ms(600));
    let body = harness.centre(".ds-toast-body").expect("the toast");
    harness.send(Input::pointer_move(body));
    harness.advance(ms(100));
    let action = harness.centre(".ds-toast-action").expect("the action");
    harness.send(Input::click(action));
    harness.advance(ms(100));
    assert_eq!(pressed(&mut harness), ["restored"]);
}
