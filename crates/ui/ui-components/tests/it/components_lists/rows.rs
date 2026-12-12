//! The row cases: Row in every accessory, leading element and state, and List, with the helper that
//! draws a listed row the way a consumer does.

use super::cases::Case;
use super::scoped::Scoped;
use dioxus::prelude::*;
use ui_components::components::content::avatar::{
    AvatarFace, AvatarShape, AvatarSize, AvatarTone, PersonHue,
};
use ui_components::components::content::status::battery_state::BatteryState;
use ui_components::components::controls::button_model::Bezel;
use ui_components::components::controls::button_model::ImagePosition;
use ui_components::components::lists::list::model::ListStyle;
use ui_components::components::lists::row::confirm::RowConfirm;
use ui_components::components::lists::row::motion::RowMotion;
use ui_components::components::lists::row::shape::{ClipBody, RowShape};
use ui_components::components::lists::row::size::RowSize;
use ui_components::prelude::*;
use ui_components::root::pass_through::DataAttr;
use ui_components::root::pass_through::DataName;
use ui_core::vocab::RowState;
use ui_style::tokens::control_size::SidebarSize;
use ui_style::tokens::hex::Hex;

/// A read row in a list: what a roster draws per entry, keyed by the consumer.
pub fn listed_row(key: &'static str) -> ListItem<&'static str> {
    ListItem::row(key, key, rsx! { Row { title: key } })
}

/// A row named `title` with `accessory`, at settings height.
fn with_accessory(title: &'static str, accessory: Accessory) -> Element {
    rsx! { Scoped { Row { title, size: RowSize::Settings, accessory } } }
}

/// A settings row named `title` led by a blue tile of `icon`, with `accessory`.
fn with_tile(title: &'static str, icon: Icon, accessory: Accessory) -> Element {
    rsx! { Scoped { Row { title, size: RowSize::Settings, leading: RowLeading::Tile(TileFace::Glyph(icon, Hex([0x0a, 0x84, 0xff]))), accessory } } }
}

/// A row in `state`.
fn in_state(state: RowState) -> Element {
    rsx! { Scoped { Row { title: "Inbox", leading: RowLeading::Icon(Icon::Inbox), state } } }
}

/// A place named for a drag, playing `drop`.
fn place(drop: DropState) -> Element {
    rsx! {
        Row {
            title: "Archive",
            leading: RowLeading::Icon(Icon::Archive),
            state: RowState { drop, ..RowState::default() },
            common: Common { data: place_name("archive"), ..Common::default() },
            onpointerenter: |_| {},
            onpointerleave: |_| {},
            onpointerup: |_| {},
        }
    }
}

/// `data-place="<name>"`.
fn place_name(name: &str) -> Vec<DataAttr> {
    match DataName::parse("place") {
        Ok(attribute) => vec![DataAttr::new(attribute, name)],
        Err(error) => panic!("{error}"),
    }
}

pub const ROW_CASES: &[Case] = &[
    // Row: each accessory.
    Case {
        component: "row",
        state: "accessory-none",
        make: || with_accessory("None", Accessory::None),
    },
    Case {
        component: "row",
        state: "accessory-check-on",
        make: || with_accessory("Home", Accessory::Check(Check::On)),
    },
    Case {
        component: "row",
        state: "accessory-check-mixed",
        make: || with_accessory("Some", Accessory::Check(Check::Mixed)),
    },
    Case {
        component: "row",
        state: "accessory-check-off",
        make: || with_accessory("Café", Accessory::Check(Check::Off)),
    },
    Case {
        component: "row",
        state: "accessory-toggle",
        make: || {
            with_accessory(
                "Headphones",
                Accessory::Toggle {
                    value: Check::On,
                    on_toggle: EventHandler::new(|_| {}),
                },
            )
        },
    },
    Case {
        component: "row",
        state: "accessory-chevron",
        make: || with_accessory("Mouse", Accessory::Chevron),
    },
    Case {
        component: "row",
        state: "accessory-text",
        make: || with_accessory("Phone", Accessory::Text("Paired".to_string())),
    },
    Case {
        component: "row",
        state: "accessory-glyph",
        make: || with_accessory("Studio 5G", Accessory::Glyph(Icon::Lock)),
    },
    Case {
        component: "row",
        state: "accessory-battery",
        make: || {
            with_accessory(
                "Headphones",
                Accessory::Battery(BatteryState {
                    level: Fraction(840),
                    ..BatteryState::default()
                }),
            )
        },
    },
    Case {
        component: "row",
        state: "accessory-spinner",
        make: || with_accessory("Café", Accessory::Spinner),
    },
    Case {
        component: "row",
        state: "accessory-badge",
        make: || with_accessory("Inbox", Accessory::Badge(12)),
    },
    Case {
        component: "row",
        state: "accessory-slot",
        make: || {
            with_accessory(
                "Projects",
                Accessory::Slot(
                    rsx! { Button { bezel: Bezel::Toolbar, image: ImagePosition::Only, icon: Icon::Ellipsis, label: "Actions", onclick: |_| {} } },
                ),
            )
        },
    },
    // Row: leading elements and heights.
    Case {
        component: "row",
        state: "leading-icon",
        make: || rsx! { Row { title: "Wi-Fi", leading: RowLeading::Icon(Icon::Wifi) } },
    },
    Case {
        component: "row",
        state: "leading-disc-on",
        make: || rsx! { Row { title: "Home", leading: RowLeading::Disc(Icon::Wifi, true), size: RowSize::Settings } },
    },
    Case {
        component: "row",
        state: "leading-disc-off",
        make: || rsx! { Row { title: "Café", leading: RowLeading::Disc(Icon::Wifi, false), size: RowSize::Settings } },
    },
    Case {
        component: "row",
        state: "leading-text",
        make: || rsx! { Row { title: "Bardo", leading: RowLeading::Text("Q".to_string()), size: RowSize::Settings } },
    },
    Case {
        component: "row",
        state: "settings-detail",
        make: || rsx! { Row { title: "Home", detail: TextLine::from("Connected"), leading: RowLeading::Icon(Icon::Wifi), size: RowSize::Settings } },
    },
    // Row: states.
    Case {
        component: "row",
        state: "selected",
        make: || {
            in_state(RowState {
                selection: true,
                ..RowState::default()
            })
        },
    },
    Case {
        component: "row",
        state: "unread",
        make: || {
            in_state(RowState {
                emphasis: true,
                ..RowState::default()
            })
        },
    },
    Case {
        component: "row",
        state: "disabled",
        make: || {
            in_state(RowState {
                availability: Availability::Disabled,
                ..RowState::default()
            })
        },
    },
    Case {
        component: "row",
        state: "busy",
        make: || {
            in_state(RowState {
                availability: Availability::Busy,
                ..RowState::default()
            })
        },
    },
    Case {
        component: "row",
        state: "drag-source",
        make: || {
            in_state(RowState {
                drop: DropState::Source,
                ..RowState::default()
            })
        },
    },
    Case {
        component: "row",
        state: "drop-target",
        make: || {
            in_state(RowState {
                drop: DropState::Target,
                ..RowState::default()
            })
        },
    },
    Case {
        component: "row",
        state: "drop-accepts",
        make: || {
            in_state(RowState {
                drop: DropState::Accepts,
                ..RowState::default()
            })
        },
    },
    Case {
        component: "row",
        state: "place-named",
        make: || place(DropState::Idle),
    },
    Case {
        component: "row",
        state: "place-drop-target",
        make: || place(DropState::Target),
    },
    Case {
        component: "row",
        state: "marked-title",
        make: || rsx! { Row { title: "Uidl notes", marks: vec![0, 1, 2, 3] } },
    },
    Case {
        component: "row",
        state: "motion-in",
        make: || rsx! { Row { title: "Added", motion: RowMotion::In } },
    },
    Case {
        component: "row",
        state: "chord-selected",
        make: || rsx! { Row { title: "Invoice.pdf", state: RowState { selection: true, ..RowState::default() }, chord: RowChord::on_selected(Shortcut(vec![ShortcutKey::Super, ShortcutKey::Char('r')])) } },
    },
    Case {
        component: "row",
        state: "shape-file",
        make: || rsx! { Row { title: "Invoice.pdf", shape: RowShape::File { thumb: None, location: "~/Documents".to_string(), modified: "Yesterday".to_string() }, size: RowSize::Settings } },
    },
    Case {
        component: "row",
        state: "shape-clip-text",
        make: || rsx! { Row { title: "Copied", shape: RowShape::Clip { body: ClipBody::Text { excerpt: "fn main() {}".to_string(), lines: 2 }, age: "2 min".to_string() } } },
    },
    Case {
        component: "row",
        state: "action",
        make: || rsx! { Row { title: "from:dana", action: RowAction::new(Icon::X, "Remove from recent", EventHandler::new(|_| {})) } },
    },
    // A row's action with the consumer's own handle on it; the row asking.
    Case {
        component: "row",
        state: "action-common",
        make: || rsx! { Row { title: "Receipts", action: RowAction::new(Icon::Ellipsis, "More", EventHandler::new(|_| {})).with_common(Common { id: Some("receipts-more".to_string()), ..Common::default() }) } },
    },
    Case {
        component: "row",
        state: "confirm",
        make: || rsx! { Row { title: "Receipts", accessory: Accessory::Badge(12), confirm: Some(RowConfirm { question: "Delete “Receipts” and its 12 messages?".to_string(), confirm: "Delete".to_string(), destructive: true, on_confirm: EventHandler::new(|()| {}), on_cancel: EventHandler::new(|()| {}) }) } },
    },
    // List: each style, a heading among rows, and an item's exit.
    Case {
        component: "list",
        state: "plain",
        make: || rsx! { Scoped { List::<&'static str> { label: "Threads", items: vec![listed_row("a")] } } },
    },
    Case {
        component: "list",
        state: "inset",
        make: || rsx! { Scoped { List::<&'static str> { label: "Networks", style: ListStyle::Inset, items: vec![ListItem::row("Home", "Home", with_accessory("Home", Accessory::Check(Check::On))), ListItem::row("Café", "Café", with_accessory("Café", Accessory::Chevron))] } } },
    },
    Case {
        component: "list",
        state: "grouped",
        make: || rsx! { Scoped { List::<&'static str> { label: "Settings", style: ListStyle::Grouped, items: vec![ListItem::row("Wi-Fi", "Wi-Fi", with_tile("Wi-Fi", Icon::Wifi, Accessory::Chevron)), ListItem::row("Sound", "Sound", with_tile("Sound", Icon::Speaker, Accessory::Text("Studio".to_string()))), ListItem::row("Dana", "Dana", rsx! { Scoped { Row { title: "Dana", size: RowSize::Settings, leading: RowLeading::Avatar(AvatarFace { initial: 'D', size: AvatarSize::Size34, tone: AvatarTone::Person(PersonHue(120)), shape: AvatarShape::Round }), accessory: Accessory::Chevron } } }), ListItem::row("About", "About", with_accessory("About", Accessory::None))] } } },
    },
    Case {
        component: "list",
        state: "grouped-selected",
        make: || rsx! { Scoped { List::<&'static str> { label: "Settings", style: ListStyle::Grouped, cursor: Some("Sound"), items: vec![ListItem::row("Wi-Fi", "Wi-Fi", with_tile("Wi-Fi", Icon::Wifi, Accessory::Chevron)), ListItem::row("Sound", "Sound", rsx! { Scoped { Row { title: "Sound", size: RowSize::Settings, leading: RowLeading::Tile(TileFace::Glyph(Icon::Speaker, Hex([0xff, 0x3b, 0x30]))), state: RowState { selection: true, ..RowState::default() } } } })] } } },
    },
    Case {
        component: "row",
        state: "leading-tile",
        make: || with_tile("Wi-Fi", Icon::Wifi, Accessory::Chevron),
    },
    Case {
        component: "row",
        state: "leading-tile-avatar",
        make: || rsx! { Row { title: "Dana", size: RowSize::Settings, leading: RowLeading::Tile(TileFace::Avatar(AvatarFace { initial: 'D', size: AvatarSize::Size34, tone: AvatarTone::Person(PersonHue(120)), shape: AvatarShape::Round })) } },
    },
    Case {
        component: "list",
        state: "source-list",
        make: || rsx! { Scoped { List::<&'static str> { label: "Places", style: ListStyle::SourceList, sidebar: SidebarSize::Large, items: vec![ListItem::heading("Favourites", rsx! { SectionHeader { title: "Favourites" } }), ListItem::row("Inbox", "Inbox", in_state(RowState::default()))] } } },
    },
    Case {
        component: "list",
        state: "cursor-held",
        make: || rsx! { Scoped { List::<&'static str> { label: "Places", cursor: Some("Inbox"), items: vec![ListItem::row("Inbox", "Inbox", in_state(RowState { selection: true, ..RowState::default() }))] } } },
    },
];
