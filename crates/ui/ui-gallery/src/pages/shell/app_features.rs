//! The App features page (design/30 section 2.11): the Today tabs that expire, the edge-peek
//! sidebar, the launcher's grouped commands in a Space's order, and Space switching by Control and
//! a digit.

use crate::pages::Section;
use base_machine::time::clock::now;
use dioxus::prelude::*;
use std::time::Duration;
use ui_components::components::app::edge_peek::EdgePeek;
use ui_components::components::controls::key_equivalent::{KeyEquivalent, KeyStyle};
use ui_components::components::menus::palette::palette_group::{
    GroupOrder, PaletteGroup, PaletteRow,
};
use ui_components::prelude::*;
use ui_components::style::tokens::control_size::ControlSize;
use ui_components::style::tokens::shape::{Corner, Radius};
use ui_core::standard_action::SpaceNumber;
use ui_spaces::space_switch::{space_pressed, space_shortcut};
use ui_spaces::today_tabs::{TodayTab, TodayTabs};

/// The App features page.
#[component]
pub fn AppFeaturesPage() -> Element {
    rsx! {
        Today {}
        Edge {}
        Grouped {}
        Spaces {}
    }
}

/// Tabs with 3 h, 20 min and 90 s left. The one about to go is drawn quieter, and each leaves by
/// the roster when its close is pressed or its time is up.
#[component]
fn Today() -> Element {
    let mut selected = use_signal(|| Some(1u8));
    let mut tabs = use_signal(|| {
        let start = now();
        vec![
            (1u8, "Older mail servers", 3 * 3600),
            (2, "UIDL stability", 20 * 60),
            (3, "Sync review notes", 90),
        ]
        .into_iter()
        .map(|(key, title, secs)| TodayTab {
            key,
            title: title.to_string(),
            leading: RowLeading::Icon(Icon::Globe),
            expires: start + Duration::from_secs(secs),
            common: Common::default(),
            onpointerenter: None,
            onpointerleave: None,
        })
        .collect::<Vec<_>>()
    });
    rsx! {
        Section { title: "Today tabs", note: "Row shaped Today in a SourceList: what each has left is trailing data, one under half an hour is quieter, the close button removes a tab, and a tab whose time runs out leaves by itself (watch the last one).",
            div { style: "width:240px",
                TodayTabs {
                    label: "Today",
                    tabs: tabs(),
                    selected: selected(),
                    onpick: move |key| selected.set(Some(key)),
                    onclose: move |key| tabs.with_mut(|tabs| tabs.retain(|tab| tab.key != key)),
                    onexpire: move |key| tabs.with_mut(|tabs| tabs.retain(|tab| tab.key != key)),
                }
            }
        }
    }
}

/// A stage with a pinned sidebar or an edge that peeks it: rest the pointer on the left edge.
#[component]
fn Edge() -> Element {
    let mut pinned = use_signal(|| false);
    let columns = if pinned() { "226px 1fr" } else { "0px 1fr" };
    rsx! {
        Section { title: "Edge-peek sidebar", note: "Hidden, the 10 px strip at the left edge waits; after a short rest the sidebar slides in from the left by a spring, floating over the content, and slides out when the pointer leaves it. A click on the strip pins it into its column.",
            div { class: "g-row",
                Button {
                    size: ControlSize::Mini,
                    label: if pinned() { "Hide the sidebar" } else { "Pin the sidebar" },
                    onclick: move |_| pinned.set(!pinned()),
                }
            }
            div { class: "g-stage", "data-wide": "true",
                div { class: "g-side-host", style: "grid-template-columns:{columns}",
                    EdgePeek {
                        label: "Sidebar",
                        pinned: pinned(),
                        onpin: move |()| pinned.set(true),
                        div { class: "g-side-body",
                            p { class: "g-name", "Inbox" }
                            p { class: "g-name", "Starred" }
                            p { class: "g-name", "Sent" }
                        }
                    }
                    div { class: "g-side-content", "Content" }
                }
            }
        }
    }
}

/// The kinds of result the launcher groups.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Apps,
    Files,
    Commands,
}

fn group(kind: Kind) -> (Kind, PaletteGroup<u8>) {
    let (title, rows): (&str, Vec<(u8, &str, Icon)>) = match kind {
        Kind::Apps => (
            "Apps",
            vec![(1, "Mail", Icon::Mail), (2, "Calendar", Icon::Clock)],
        ),
        Kind::Files => ("Files", vec![(3, "Quarterly report.pdf", Icon::Folder)]),
        Kind::Commands => (
            "Commands",
            vec![(4, "Lock", Icon::Lock), (5, "Log Out", Icon::Power)],
        ),
    };
    let rows = rows
        .into_iter()
        .map(|(value, title, icon)| PaletteRow {
            leading: RowLeading::Icon(icon),
            accessory: Accessory::None,
            ..PaletteRow::new(value, title)
        })
        .collect();
    (kind, PaletteGroup::list(title, rows))
}

/// Two Spaces, two orders: the same results, grouped by kind under their section headers.
#[component]
fn Grouped() -> Element {
    let panel = |label: &'static str, order: Vec<Kind>| {
        let groups = GroupOrder(order).arrange(vec![
            group(Kind::Apps),
            group(Kind::Files),
            group(Kind::Commands),
        ]);
        rsx! {
            div { class: "g-launcher",
                Surface { material: Material::Sheet, radius: Some(Corner::Token(Radius::Panel)),
                    CommandPalette::<u8> {
                        label,
                        placeholder: label,
                        query: String::new(),
                        tokens: Vec::new(),
                        groups,
                        empty: "Nothing matches.",
                        oninput: |_| {},
                        onpick: |_| {},
                        onclose: |_| {},
                        host: CommandPaletteHost::Surface,
                    }
                }
            }
        }
    };
    rsx! {
        Section { title: "Grouped launcher commands", note: "CommandPalette groups its results by kind, each under a SectionHeader; GroupOrder puts a Space's kinds first. Left: the Work Space (apps, files, commands). Right: the Home Space (commands first).",
            div { class: "g-row g-row-top", style: "min-height:460px",
                {panel("Work", vec![Kind::Apps, Kind::Files, Kind::Commands])}
                {panel("Home", vec![Kind::Commands, Kind::Apps])}
            }
        }
    }
}

/// Focus the field and press Control and a digit: the swatch takes that Space's colour and
/// cross-fades over `--t-big`.
#[component]
fn Spaces() -> Element {
    let mut space = use_signal(|| 1u8);
    let keys = use_keys();
    rsx! {
        Section { title: "Space switching", note: "Control and 1 to 9 switch to that Space (Command and a digit are left to the apps). The frame's colour cross-fades over --t-big.",
            div { class: "g-row",
                div {
                    class: "g-space-key",
                    tabindex: "0",
                    "data-space": "{space}",
                    onkeydown: move |event| {
                        let pressed = keys
                            .with_keymap(|keymap| space_pressed(keymap, &event.key(), event.modifiers()));
                        if let Some(next) = pressed {
                            event.prevent_default();
                            space.set(next.get());
                        }
                    },
                    "Focus here, then press ⌃1 to ⌃9: Space {space}"
                }
                for n in 1u8..=3 {
                    if let Some(number) = SpaceNumber::new(n) {
                        KeyEquivalent { shortcut: space_shortcut(number), style: KeyStyle::Cap, size: ControlSize::Small }
                    }
                }
            }
        }
    }
}
