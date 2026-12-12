//! Menu hints and toggles (design/30 section 2.4): a trailing hint in place of a second line, and
//! items that keep their menu open.

use crate::pages::{Section, Specimen};
use dioxus::prelude::*;
use ui_components::host::measure::Anchor;
use ui_components::prelude::*;

/// Snooze times with the time each lands on, as the Mac's menu would carry it: at the end.
fn snooze() -> Vec<MenuItem<u8>> {
    vec![
        MenuItem::Header("Snooze until".to_string()),
        MenuItem::new(1, "Later today").with_hint("6:00 PM"),
        MenuItem::new(2, "Tomorrow").with_hint("Thu 8:00 AM"),
        MenuItem::new(3, "This weekend").with_hint("Sat 9:00 AM"),
        MenuItem::new(4, "Next week").with_hint("Mon 8:00 AM"),
        MenuItem::Separator,
        MenuItem::new(5, "Pick a date…")
            .with_key(Shortcut(vec![ShortcutKey::Super, ShortcutKey::Char('d')])),
    ]
}

/// A set of labels that toggle in place: every label keeps the menu open.
fn label_menu(on: &[u8]) -> Vec<MenuItem<u8>> {
    let label = |value: u8, name: &str| {
        let state = if on.contains(&value) {
            Check::On
        } else {
            Check::Off
        };
        MenuItem::new(value, name)
            .with_check(state)
            .with_keep_open(true)
    };
    vec![
        MenuItem::Header("Labels".to_string()),
        label(1, "Invoices"),
        label(2, "Travel"),
        label(3, "Family"),
        MenuItem::Separator,
        MenuItem::new(9, "Done"),
    ]
}

/// `value` in `on` if it was not, out of it if it was.
fn flip(mut on: Signal<Vec<u8>>, value: u8) {
    on.with_mut(|on| match on.iter().position(|at| *at == value) {
        Some(at) => {
            on.remove(at);
        }
        None => on.push(value),
    });
}

/// The hint specimen and the toggling menu.
#[component]
pub fn Hints() -> Element {
    let on = use_signal(|| vec![1u8]);
    rsx! {
        Section {
            title: "Menu: hints and toggles",
            note: "The Mac's menu has no second line, so what an item adds to its title (the time a snooze lands on) stands at its end, faint, before any key equivalent. An item with keep_open yields at once and leaves the menu up with no blink, so a set of toggles is one menu; the caller redraws the checks.",
            div { class: "g-row g-row-top",
                Specimen { name: "Hints", code: "MenuItem::new(1, \"Later today\").with_hint(\"6:00 PM\")".to_string(),
                    div { class: "g-menu-card",
                        Menu::<u8> {
                            placement: MenuPlacement::Popup,
                            anchor: Anchor::Point(Point::default()),
                            items: snooze(),
                            flow: Flow::Inline,
                            active: MenuCursor::Controlled(Some(1)),
                            onpick: |_| {},
                            onclose: |()| {},
                        }
                    }
                }
                Specimen { name: "Keeps open", code: "MenuItem::new(1, \"Invoices\").with_keep_open(true)".to_string(),
                    div { class: "g-menu-card",
                        Menu::<u8> {
                            placement: MenuPlacement::Popup,
                            anchor: Anchor::Point(Point::default()),
                            items: label_menu(&on()),
                            flow: Flow::Inline,
                            onpick: move |value: u8| {
                                if value < 9 {
                                    flip(on, value);
                                }
                            },
                            onclose: |()| {},
                        }
                    }
                }
            }
        }
    }
}
