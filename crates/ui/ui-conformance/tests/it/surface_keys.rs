//! The keys of a sheet: the keyboard stays where it is inside it as a menu it opened closes, Tab
//! and Shift+Tab go round both ways, and Return on a focused button is that button's, not the
//! default's.

use dioxus::prelude::*;
use std::time::Duration;
use ui_components::components::controls::button_model::Answers;
use ui_components::host::measure::{Anchor, MountedRef};
use ui_components::prelude::*;
use ui_harness::{Clock, Harness, HarnessConfig, Input, Viewport};

const VIEW: Viewport = Viewport {
    width: 640,
    height: 420,
    scale_percent: 100,
};

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Page() -> Element {
    let mut log = use_signal(Vec::<String>::new);
    let mut menu = use_signal(|| false);
    let mut anchor = use_signal(|| None::<MountedRef>);
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window,
            div { style: "height:400px",
                p { class: "log", {log().join(",")} }
                Sheet {
                    label: "Options".to_owned(),
                    onclose: move |()| log.with_mut(|log| log.push("closed".to_owned())),
                    on_return: move |()| log.with_mut(|log| log.push("default".to_owned())),
                    div { id: "more",
                        Button {
                            common: Common { mounted: Some(EventHandler::new(move |event: MountedEvent| anchor.set(Some(MountedRef(event.data()))))), ..Common::default() },
                            label: "More",
                            onclick: move |_| menu.set(true),
                        }
                    }
                    div { id: "cancel",
                        Button {
                            label: "Cancel",
                            answers: Answers::Escape,
                            onclick: move |_| log.with_mut(|log| log.push("cancel".to_owned())),
                        }
                    }
                    // Not drawn, so no stop of the keyboard's, though it is the last button.
                    div { style: "display:none", Button { label: "Hidden", onclick: |_| {} } }
                    if let (true, Some(at)) = (menu(), anchor()) {
                        Menu::<u8> {
                            placement: MenuPlacement::Popup,
                            anchor: Anchor::Mounted(at),
                            items: vec![MenuItem::new(0, "Rename")],
                            onpick: |_| {},
                            onclose: move |()| menu.set(false),
                        }
                    }
                }
            }
        }
    }
}

fn start() -> Harness {
    let mut harness = Harness::new(Page, HarnessConfig::new(VIEW).with_clock(Clock::Virtual));
    harness.advance(Duration::from_millis(600));
    assert!(harness.focus_of(".ds-sheet"), "{}", harness.html());
    harness
}

fn press(harness: &mut Harness, key: ShortcutKey) {
    harness.send(Input::key(key));
    harness.advance(Duration::from_millis(100));
}

fn back(harness: &mut Harness) {
    harness.send(Input::chord(&[ShortcutKey::Shift], ShortcutKey::Tab));
    harness.advance(Duration::from_millis(100));
}

#[test]
fn a_menu_closing_over_a_sheet_leaves_the_keyboard_on_what_opened_it() {
    let mut harness = start();
    press(&mut harness, ShortcutKey::Tab);
    assert!(harness.focus_of("#more button"), "{}", harness.html());
    press(&mut harness, ShortcutKey::Enter);
    harness.advance(Duration::from_millis(600));
    assert_eq!(harness.count(".ds-menu"), 1, "{}", harness.html());
    press(&mut harness, ShortcutKey::Escape);
    harness.advance(Duration::from_millis(600));
    assert_eq!(harness.count(".ds-menu"), 0, "{}", harness.html());
    assert!(harness.focus_of("#more button"), "{}", harness.html());
}

#[test]
fn tab_and_shift_tab_go_round_a_sheet_both_ways() {
    let mut harness = start();
    back(&mut harness);
    assert!(harness.focus_of("#cancel button"), "{}", harness.html());
    press(&mut harness, ShortcutKey::Tab);
    assert!(harness.focus_of("#more button"), "{}", harness.html());
    back(&mut harness);
    assert!(harness.focus_of("#cancel button"), "{}", harness.html());
}

#[test]
fn return_on_a_focused_button_is_that_buttons_not_the_defaults() {
    let mut harness = start();
    press(&mut harness, ShortcutKey::Enter);
    assert_eq!(harness.text_of(".log").as_deref(), Some("default"));
    press(&mut harness, ShortcutKey::Tab);
    press(&mut harness, ShortcutKey::Tab);
    assert!(harness.focus_of("#cancel button"), "{}", harness.html());
    press(&mut harness, ShortcutKey::Enter);
    assert_eq!(harness.text_of(".log").as_deref(), Some("default,cancel"));
}
