//! What a screen reader follows through a list: the element that holds the keyboard names the item
//! the keys rest on (`aria-activedescendant`), and a key an input method is composing with submits
//! nothing.

use dioxus::prelude::*;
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
fn Page() -> Element {
    let row = Callback::new(|key: u32| rsx! { Row { title: "Virtual {key}" } });
    let items: Vec<ListItem<u32>> = (0..3u32)
        .map(|key| {
            ListItem::row(
                key,
                format!("Plain {key}"),
                rsx! { Row { title: "Plain {key}" } },
            )
        })
        .collect();
    let mut sent = use_signal(|| 0u32);
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window,
            div { class: "virtual", style: "height:100px; width:300px; display:flex; flex-direction:column",
                VirtualList::<u32> {
                    label: "Virtual",
                    keys: (0..100).collect::<Vec<u32>>(),
                    row,
                    height: RowHeight::Fixed(Px(20.0)),
                    cursor: Some(2),
                }
            }
            div { class: "plain",
                List::<u32> { label: "Plain", items, cursor: Some(1) }
            }
            div { class: "field",
                TextField {
                    label: "Name",
                    value: "",
                    oninput: |_| {},
                    onsubmit: move |_| sent += 1,
                }
            }
            p { class: "sent", "{sent}" }
        }
    }
}

fn harness() -> Harness {
    Harness::new(Page, HarnessConfig::new(VIEW).with_clock(Clock::Virtual))
}

/// The name of the item the list in `list` names as active.
fn active(harness: &Harness, list: &str) -> Option<String> {
    let id = harness.attr(&format!("{list} [role=listbox]"), "aria-activedescendant")?;
    harness.attr(&format!("[id=\"{id}\"]"), "aria-label")
}

#[test]
fn a_list_names_the_row_its_keys_rest_on() {
    let harness = harness();
    assert_eq!(active(&harness, ".virtual").as_deref(), Some("Virtual 2"));
    assert_eq!(active(&harness, ".plain").as_deref(), Some("Plain 1"));
}

#[test]
fn return_that_takes_a_candidate_does_not_submit_the_field() {
    let mut harness = harness();
    let at = harness.centre(".field input").expect("laid out");
    harness.send(Input::click(at));
    harness.send(Input::ime_start());
    harness.send(Input::ime_update("ni", 2));
    harness.send(Input::key(ShortcutKey::Enter));
    assert_eq!(harness.text_of(".sent").as_deref(), Some("0"));
    harness.send(Input::ime_commit("你"));
    harness.send(Input::key(ShortcutKey::Enter));
    assert_eq!(harness.text_of(".sent").as_deref(), Some("1"));
}
