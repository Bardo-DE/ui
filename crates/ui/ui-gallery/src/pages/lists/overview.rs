//! Lists: a live `List` of rows that leave by the roster, heal and come back on undo; `Row` in
//! every state; a source list; the notification column; the drag ghost.

use crate::pages::Section;
use dioxus::prelude::*;
use ui_components::components::controls::button_model::Bezel;
use ui_components::prelude::*;
use ui_components::stack::toast_hub::{UndoToken, use_toast_hub};
use ui_components::style::tokens::control_size::ControlSize;
use ui_core::vocab::RowState;

/// One sample thread: sender, subject, snippet, time.
type ThreadSample = (&'static str, &'static str, &'static str, &'static str);

const THREADS: [ThreadSample; 8] = [
    (
        "Dana Okafor",
        "Re: UIDL stability across servers",
        "Treat UIDL as stable only while UIDVALIDITY holds.",
        "09:41",
    ),
    (
        "Sam Lindqvist",
        "Notes from the sync review",
        "Three things to change before the next wave.",
        "09:12",
    ),
    (
        "Priya Raman",
        "Invoice #2291 for September",
        "Attached, as discussed on the call.",
        "Tue",
    ),
    (
        "Léa Martin",
        "Lunch on Thursday?",
        "The place by the river opens again this week.",
        "Mon",
    ),
    (
        "GitHub",
        "[bardo] Wave 2 merged",
        "Seven branches, forty-one files changed.",
        "Sun",
    ),
    (
        "Tomás Ferreira",
        "Photos from the trip",
        "Twelve of them, the good ones anyway.",
        "Sat",
    ),
    (
        "Mei Chen",
        "Draft: the adoption guide",
        "Could you read section three before Friday?",
        "Fri",
    ),
    (
        "Hannah Weiss",
        "Your parcel is on its way",
        "Delivery expected tomorrow before noon.",
        "Thu",
    ),
];

/// A thread by the list's own key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct ThreadId(u32);

impl ThreadId {
    fn thread(self) -> ThreadSample {
        THREADS[self.0 as usize % THREADS.len()]
    }

    /// Every other thread is unread, so both exit weights can be watched.
    fn emphasis(self) -> bool {
        self.0.is_multiple_of(2)
    }
}

/// The lists page.
#[component]
pub fn ListsPage() -> Element {
    rsx! {
        LiveList {}
        Grouped {}
        crate::pages::lists::rows::RowGallery {}
        crate::pages::lists::headers::HeaderGallery {}
        crate::pages::lists::virtual_rows::VirtualGallery {}
        crate::pages::lists::collection::CollectionGallery {}
        crate::pages::lists::file_table::FileTableGallery {}
        crate::pages::lists::sidebar::Sidebar {}
        Tiles {}
    }
}

/// Removed rows, newest last, each with the place it left and the undo token its toast carries.
type Removed = Vec<(usize, ThreadId, UndoToken)>;

#[component]
fn LiveList() -> Element {
    let mut keys = use_signal(|| (0..5).map(ThreadId).collect::<Vec<_>>());
    let mut next = use_signal(|| 5u32);
    let mut removed = use_signal(Removed::new);
    let mut selected = use_signal(|| None::<ThreadId>);
    let toasts = use_toast_hub();
    let mut remove = move |text: &str| {
        let target = selected().or_else(|| keys.peek().first().copied());
        let Some(key) = target else { return };
        let Some(at) = keys.peek().iter().position(|shown| *shown == key) else {
            return;
        };
        keys.with_mut(|keys| keys.retain(|shown| *shown != key));
        let token = UndoToken(u64::from(key.0));
        removed.with_mut(|removed| removed.push((at, key, token)));
        selected.set(None);
        toasts.push(format!("{text} “{}”", key.thread().1), Some(token));
    };
    let mut restore = move |token: Option<UndoToken>| {
        let found = removed.with_mut(|removed| {
            let at = match token {
                Some(token) => removed.iter().rposition(|(_, _, seen)| *seen == token)?,
                None => removed.len().checked_sub(1)?,
            };
            Some(removed.remove(at))
        });
        if let Some((at, key, _)) = found {
            keys.with_mut(|keys| keys.insert(at.min(keys.len()), key));
        }
    };
    let pulled = toasts.last_undo();
    let mut handled = use_signal(|| None::<UndoToken>);
    use_effect(move || {
        if pulled.is_some() && *handled.peek() != pulled {
            handled.set(pulled);
            restore(pulled);
        }
    });
    let items: Vec<ListItem<ThreadId>> = keys()
        .into_iter()
        .map(|id| {
            ListItem::row(
                id,
                id.thread().1,
                rsx! {
                    ThreadLine {
                        id,
                        selection: selected() == Some(id),
                        onselect: move |id| selected.set(Some(id)),
                    }
                },
            )
        })
        .collect();
    rsx! {
        Section {
            title: "List: rows that come and go",
            note: "Remove the selected row (or the first). The row fades and slides up. The rows below close into the gap; Undo, or pull the toast's tab, brings the row back. Up and Down move the cursor and stop at the ends; letters jump to the next subject that starts with them.",
            div { class: "g-row",
                Button { label: "Add a row", icon: Some(Icon::Plus),
                    onclick: move |_| {
                        let id = ThreadId(next());
                        next += 1;
                        keys.with_mut(|keys| keys.insert(0, id));
                    },
                }
                Button { label: "Archive", icon: Some(Icon::Archive), onclick: move |_| remove("Archived") }
                Button { bezel: Bezel::Inline, label: "Undo", icon: Some(Icon::Undo), onclick: move |_| restore(None) }
            }
            div { class: "g-list",
                List::<ThreadId> {
                    label: "Threads",
                    items,
                    cursor: selected(),
                    onselect: move |id| selected.set(Some(id)),
                }
            }
        }
    }
}

#[component]
fn ThreadLine(id: ThreadId, selection: bool, onselect: EventHandler<ThreadId>) -> Element {
    let (_, subject, _, time) = id.thread();
    rsx! {
        Row {
            state: RowState { selection, emphasis: id.emphasis(), ..RowState::default() },
            title: TextLine::from(subject),
            accessory: Accessory::Text(time.to_string()),
            onclick: move |_| onselect.call(id),
        }
    }
}

#[component]
fn Tiles() -> Element {
    let mut ghost = use_signal(|| Check::Off);
    rsx! {
        Section { title: "Drag ghost",
            p { class: "g-note", "The drag ghost is fixed to the window: it follows the pointer while a row is dragged; here it is pinned near the top right." }
            div { class: "g-row",
                Button {
                    size: ControlSize::Mini,
                    label: "Show the drag ghost",
                    value: Some(ghost()),
                    onclick: move |_| ghost.set(ghost().flipped()),
                }
            }
            if ghost() == Check::On {
                DragGhost { title: "Re: UIDL stability across servers", sub: "Dana Okafor · 09:41", at: Point { x: Px(760.0), y: Px(140.0) } }
            }
        }
    }
}

/// The grouped list (design/34-MODERN-LOOK.md section 3.5): System Settings' inset groups.
#[component]
fn Grouped() -> Element {
    rsx! {
        Section {
            title: "List: grouped",
            note: "ListStyle::Grouped (the old Inset, drawn the same): one rounded group on the grouped ground, no outline; rows 48 high with a 28 px icon tile or a 32 px avatar, a chevron on rows that open something, a hairline from the row's text to the edge with none above the first row or below the last, and the quiet wash for the selection.",
            div { class: "g-stage-pad", style: "width:420px;background:var(--surface-2)",
                crate::pages::forms::grouped::Panes {}
            }
        }
    }
}
