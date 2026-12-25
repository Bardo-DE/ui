//! `VirtualList`: a list of thousands of rows, of one height or one per key, that mounts only the
//! rows near the viewport. Its scroll state is a `ScrollerRef`: the rows to mount come from `Scroll::rows`
//! over it, a cursor the owner moves is kept in view by revealing its row, and the end of the list
//! coming near is reported for paging. A row the owner removes while it is mounted plays the
//! list's exit where it stood and the rows below heal, as in `List`: the mounted rows are a
//! `use_roster` roster (`Roster::leave_from_render` for a removal, the window's keys as its list),
//! so a row that only scrolled out of the window is unmounted at once and nothing heals for it.

use crate::components::controls::scroller::handle::{ScrollerRef, use_scroller};
use crate::components::controls::scroller::view::Scroller;
use crate::components::lists::item_id::{Identified, item_id, use_items_id};
use crate::components::lists::list::entry::SetPlace;
use crate::components::lists::list::keys::{ListKey, list_key, unchorded};
use crate::components::lists::list::list::node_key;
use crate::components::lists::virtual_list::layout::Layout;
use crate::components::lists::virtual_list::model::{
    Change, RowHeight, anchored, departed, paged, roved,
};
use crate::root::common::Common;
use crate::stack::roving::{Edge, Rove};
use base_machine::time::clock::sleep;
use base_words::Word;
use dioxus::prelude::*;
use std::hash::Hash;
use std::time::Duration;
use ui_core::geometry::scroll::{Scroll, ScrollSpan};
use ui_core::geometry::units::Px;
use ui_motion::presence::{Exit, Presence};
use ui_motion::roster::{RosterEntry, RowPitch};
use ui_motion::use_roster::{LeaveBy, RosterSpec, use_roster_from};

/// The fewest rows mounted around the viewport besides the visible ones, when `overscan` is not
/// set (it is otherwise a viewport's worth).
const OVERSCAN_ROWS: usize = 4;
/// How many rows from the end `near_end` starts to be reported.
const PAGE_ROWS: usize = 10;
/// How long End waits for a page that was asked for before it gives up: the owner has no more.
const PAGE_WAIT: Duration = Duration::from_secs(10);

/// A row that left while mounted: what it drew and how tall it was, for as long as it plays out.
struct Exiting<K> {
    key: K,
    content: Element,
    height: Px,
}

/// What the list remembers between renders.
struct Memory<K> {
    /// The keys as of the last render.
    keys: Vec<K>,
    /// The cursor's index in `keys`.
    cursor: Option<usize>,
    /// The index in `keys` of the first mounted row.
    start: usize,
    /// The mounted rows, in order, as they were drawn.
    shown: Vec<(K, Element)>,
    /// Rows that left while mounted and are still playing their exit.
    exiting: Vec<Exiting<K>>,
    /// Where the rows lay as of the last render.
    layout: Layout,
    /// How far to scroll once this render is drawn so the rows being looked at stay put, and how
    /// long the content then is.
    anchor: Option<(Px, Px)>,
    /// How many anchors have been asked for: the effect that scrolls runs when it grows.
    anchors: u32,
}

/// `keys`, each drawn by `row` only while it is within the viewport (and `overscan` rows around
/// it); `overscan` is how many rows, `None` for a viewport's worth (and at least four). `height` is every row's height, one for all or one per key. `cursor` is the key the owner's keys rest on: it is kept
/// in view, and the arrow keys, Home and End ask `onselect` to move it, Enter and Space ask
/// `onpick`, and Page Up and Page Down move it a screenful. An owner whose arrows do more than
/// move (they open the row) gives no `onselect` and moves the cursor itself: `onpage` then hears
/// the key a screenful from the cursor for Page Up and Page Down (it wins over `onselect`). A key the list answers goes no
/// further; a named key held with a modifier is left to the application. `near_end` is called when
/// fewer than `page_rows` rows lie below the viewport, and again when the list grows and it is
/// still so. A row's content must fit its height.
///
/// `total` is how many rows the whole list has, for an owner that lists them a page at a time:
/// End then asks `near_end` until that many are listed and selects the last. It stops waiting
/// when the viewer does something else (another key, a press on the list, the cursor moved), or
/// when a page it asked for does not come: an owner that has no more may also lower `total`.
///
/// A key the owner stops listing while its row is mounted plays `exit` where it stood and the
/// rows below heal, unless `change` says the keys were replaced: then the row is gone at once. A
/// key listed again before its exit settles is an ordinary row again.
#[component]
pub fn VirtualList<K: Clone + Eq + Hash + 'static>(
    label: String,
    keys: Vec<K>,
    row: Callback<K, Element>,
    height: RowHeight<K>,
    #[props(default)] overscan: Option<usize>,
    #[props(default)] cursor: Option<K>,
    #[props(default)] onselect: Option<EventHandler<K>>,
    #[props(default)] onpick: Option<EventHandler<K>>,
    #[props(default)] onpage: Option<EventHandler<K>>,
    #[props(default)] near_end: Option<EventHandler<()>>,
    #[props(default = PAGE_ROWS)] page_rows: usize,
    #[props(default)] total: Option<usize>,
    #[props(default = Exit::Row)] exit: Exit,
    #[props(default)] change: Change,
    #[props(default)] common: Common,
) -> Element {
    let len = keys.len();
    let scroller = use_scroller();
    let memory = use_hook(|| {
        CopyValue::new(Memory {
            keys: keys.clone(),
            cursor: None,
            start: 0,
            shown: Vec::new(),
            exiting: Vec::new(),
            layout: Layout::Even {
                pitch: Px(0.0),
                len: 0,
            },
            anchor: None,
            anchors: 0,
        })
    });
    let layout = height.layout(&keys, &memory.peek().layout);
    let window = use_memo(use_reactive(
        (&layout, &overscan),
        move |(layout, overscan)| {
            let seen = *scroller.scroll().read();
            layout.window(
                seen,
                layout.overscan(seen.viewport, overscan, OVERSCAN_ROWS),
            )
        },
    ));
    // Whether End was asked for and the last row is not listed yet.
    let mut seeking = use_hook(|| CopyValue::new(false));
    let mut sought_from = use_hook(|| CopyValue::new(cursor.clone()));
    if *sought_from.peek() != cursor {
        sought_from.set(cursor.clone());
        seeking.set(false);
    }
    // How many pages End has asked for: the wait for one ends only if no later one was asked.
    let mut asks = use_hook(|| CopyValue::new(0u32));
    let await_page = use_callback(move |()| {
        let ask = asks.peek().wrapping_add(1);
        asks.set(ask);
        spawn(async move {
            sleep(PAGE_WAIT).await;
            if *asks.peek() == ask {
                seeking.set(false);
            }
        });
    });
    let last_listed = use_callback(move |()| {
        let last = memory.peek().keys.last().cloned();
        if let (Some(last), Some(onselect)) = (last, onselect) {
            onselect.call(last);
        }
    });
    let sought = total.map(|total| Sought {
        seeking,
        total,
        last_listed,
        await_page,
    });
    use_paging(scroller, &layout, page_rows, near_end, sought);
    let end = window().end.min(len);
    let start = window().start.min(end);
    let roster = use_roster_from(
        &keys[start..end],
        RosterSpec {
            leave: LeaveBy::Action,
            exit,
            pitch: RowPitch(Px(0.0)),
            on_settled: None,
        },
    );
    let mut mem = memory;
    let mut state = mem.write();
    if state.keys != keys {
        let before = state.start..state.start + state.shown.len();
        if change == Change::Edit {
            let seen = *scroller.scroll().peek();
            if let Some(shift) = anchored(&state.keys, &state.layout, &keys, &layout, seen) {
                state.anchor = Some((shift, layout.total()));
                state.anchors += 1;
            }
        }
        let gone = match change {
            Change::Edit => departed(&state.keys, before, &keys, &state.layout),
            Change::Replace => Vec::new(),
        };
        for gone in &gone {
            let content = state
                .shown
                .iter()
                .find(|(key, _)| *key == gone.key)
                .map_or_else(|| rsx! {}, |(_, content)| content.clone());
            state.exiting.push(Exiting {
                key: gone.key.clone(),
                content,
                height: gone.height,
            });
            roster
                .pitches()
                .set(gone.key.clone(), RowPitch(gone.height));
        }
        roster.leave_from_render(gone.into_iter().map(|gone| gone.key).collect());
        state.keys.clone_from(&keys);
    }
    roster.list_from_render(keys[start..end].to_vec());
    let entries = roster.entries();
    state.exiting.retain(|exiting| {
        entries
            .iter()
            .any(|entry| entry.key == exiting.key && matches!(entry.presence, Presence::Leaving(_)))
    });
    state.layout = layout.clone();
    state.cursor = cursor
        .as_ref()
        .and_then(|cursor| keys.iter().position(|key| key == cursor));
    let cursor_at = state.cursor;
    let anchors = state.anchors;
    let items = items(&mut state, &entries, start, len, &layout, row);
    drop(state);
    use_anchor(scroller, memory, anchors);
    use_cursor_reveal(
        scroller,
        cursor_at.map(|at| (keys[at].clone(), layout.span(at))),
        layout.total(),
    );
    let onkeydown = move |event: KeyboardEvent| {
        let (key, modifiers) = (event.key(), event.modifiers());
        let Some(act) = list_key(&key, modifiers).filter(|_| unchorded(&key, modifiers)) else {
            return;
        };
        let mut seeking = seeking;
        seeking.set(false);
        let held = memory.peek();
        let at = held.cursor;
        let len = held.keys.len();
        let to = match act {
            ListKey::Move(Rove::Edge(Edge::Last))
                if total.is_some_and(|total| total > len)
                    && near_end.is_some()
                    && onselect.is_some() =>
            {
                event.prevent_default();
                event.stop_propagation();
                seeking.set(true);
                if len > 0 {
                    scroller.reveal(held.layout.span(len - 1));
                }
                drop(held);
                if let Some(near_end) = near_end {
                    await_page.call(());
                    near_end.call(());
                }
                return;
            }
            ListKey::Move(rove) => roved(at, len, rove),
            ListKey::Page(step) => {
                let viewport = scroller.scroll().peek().viewport;
                paged(&held.layout, at, viewport, step)
            }
            ListKey::Pick => {
                if let (Some(at), Some(onpick)) = (at, onpick) {
                    let key = held.keys[at].clone();
                    drop(held);
                    event.prevent_default();
                    event.stop_propagation();
                    onpick.call(key);
                }
                return;
            }
            ListKey::Jump(_) => return,
        };
        let hears = match act {
            ListKey::Page(_) => onpage.or(onselect),
            _ => onselect,
        };
        if let (Some(to), Some(hears)) = (to, hears) {
            let key = held.keys[to].clone();
            drop(held);
            event.prevent_default();
            event.stop_propagation();
            hears.call(key);
        }
    };
    let data = common.data_attributes();
    let items_id = use_items_id();
    // Named only while its row is drawn: a row scrolled out of the window has no element.
    let active = cursor.as_ref().map(node_key).filter(|at| {
        items
            .iter()
            .any(|item| item.place.is_some() && item.node == *at)
    });
    let (above, below) = (layout.top(start).0, layout.below(end).0);
    rsx! {
        div {
            class: common.class("ds-virtual-list"),
            id: common.id.clone(),
            role: "listbox",
            // A list with no rows is no Tab stop: there is nothing to do in it.
            tabindex: if len == 0 { "-1" } else { "0" },
            "aria-activedescendant": active.map(|at| item_id(&items_id, at)),
            "data-cursor": cursor_at.is_none().then_some("none"),
            "aria-label": common.aria_label.clone().unwrap_or(label),
            onkeydown,
            onpointerdown: move |_| {
                let mut seeking = seeking;
                seeking.set(false);
            },
            ..data,
            Scroller { scroller,
                div { class: "ds-virtual-spacer", style: "height:{above}px" }
                for item in items {
                    div {
                        key: "{item.node}",
                        class: "ds-list-item",
                        role: "none",
                        "aria-posinset": item.place.map(SetPlace::posinset),
                        "aria-setsize": item.place.map(SetPlace::setsize),
                        "data-presence": item.presence,
                        "data-exit": item.exit,
                        style: item.style,
                        Identified { id: item_id(&items_id, &item.node), place: item.place, {item.content} }
                    }
                }
                div { class: "ds-virtual-spacer", style: "height:{below}px" }
            }
        }
    }
}

/// One row to draw: its node, its motion state, its inline style and its content.
struct Item {
    node: String,
    /// Where it stands among the listed keys; a leaving row is no longer one of them.
    place: Option<SetPlace>,
    presence: Option<&'static str>,
    exit: Option<&'static str>,
    style: String,
    content: Element,
}

/// A row's inline style: its height, and the distance it heals from.
fn row_style(height: Px, heal: Option<Px>) -> String {
    match heal {
        Some(dy) => format!("height:{}px;--dy:{}px", height.0, dy.0),
        None => format!("height:{}px", height.0),
    }
}

/// The roster's rows in order, each leaving row where it stood, and what was drawn recorded for
/// the next render. `start` is the index among the `len` keys of the first row that is not leaving.
fn items<K: Clone + Eq + Hash + 'static>(
    state: &mut Memory<K>,
    entries: &[RosterEntry<K>],
    start: usize,
    len: usize,
    layout: &Layout,
    row: Callback<K, Element>,
) -> Vec<Item> {
    let mut items = Vec::with_capacity(entries.len());
    let mut shown = Vec::with_capacity(entries.len());
    let mut at = start;
    for entry in entries {
        if let Presence::Leaving(exit) = entry.presence {
            if let Some(gone) = state.exiting.iter().find(|gone| gone.key == entry.key) {
                items.push(Item {
                    node: node_key(&entry.key),
                    place: None,
                    presence: Some("leaving"),
                    exit: Some(exit.slug()),
                    style: row_style(gone.height, None),
                    content: gone.content.clone(),
                });
            }
            continue;
        }
        let content = row.call(entry.key.clone());
        let heal = entry.heal.map(|heal| heal.dy);
        items.push(Item {
            node: node_key(&entry.key),
            place: Some(SetPlace { index: at, len }),
            presence: heal.map(|_| "healing"),
            exit: None,
            style: row_style(layout.height(at), heal),
            content: content.clone(),
        });
        shown.push((entry.key.clone(), content));
        at += 1;
    }
    state.start = start;
    state.shown = shown;
    items
}

/// Scroll the cursor's row, at `cursor`'s span, into view when the cursor moves to another key,
/// and once the scroller has been measured. A span that moves because the rows above it changed
/// is not the cursor moving: the viewer's place is theirs. The owner reveals a row it asks
/// for with the scroller.
pub(crate) fn use_cursor_reveal<K: Clone + PartialEq + 'static>(
    scroller: ScrollerRef,
    cursor: Option<(K, ScrollSpan)>,
    content: Px,
) {
    let measured = use_memo(move || scroller.scroll().read().viewport.0 > 0.0);
    let key = cursor.as_ref().map(|(key, _)| key.clone());
    let mut span = use_hook(|| CopyValue::new(None::<ScrollSpan>));
    span.set(cursor.map(|(_, span)| span));
    // How long the content is now: the last one observed may be shorter, as when the keys grew
    // to the whole list and the cursor went to its end in one step.
    let mut long = use_hook(|| CopyValue::new(content));
    long.set(content);
    use_effect(use_reactive((&key,), move |(key,)| {
        // Before that nothing is in view and every row would seem to need scrolling to.
        if !measured() {
            return;
        }
        if let (Some(_), Some(span)) = (key, *span.peek()) {
            scroller.reveal_in(span, *long.peek());
        }
    }));
}

/// Scroll by the shift the last change of the keys asked for, once its render is drawn, so the
/// rows being looked at stay where they were.
fn use_anchor<K: 'static>(scroller: ScrollerRef, memory: CopyValue<Memory<K>>, anchors: u32) {
    let mut memory = memory;
    use_effect(use_reactive((&anchors,), move |(_,)| {
        let asked = memory
            .try_write()
            .ok()
            .and_then(|mut held| held.anchor.take());
        if let Some((shift, content)) = asked {
            scroller.by_in(shift, content);
        }
    }));
}

/// What End is after while the whole list is not listed yet.
#[derive(Clone, Copy)]
struct Sought {
    /// Whether End was asked for and the last row is not listed yet.
    seeking: CopyValue<bool>,
    /// How many rows the whole list has.
    total: usize,
    /// Selects the last row.
    last_listed: Callback<()>,
    /// Starts the wait for a page just asked for.
    await_page: Callback<()>,
}

/// Report the end of the list coming near, and again when the list grows and it still is. With
/// End asked for (`sought`) keep asking until it is all listed, then select the last row.
fn use_paging(
    scroller: ScrollerRef,
    layout: &Layout,
    page_rows: usize,
    near_end: Option<EventHandler<()>>,
    sought: Option<Sought>,
) {
    let near = use_memo(use_reactive(
        (layout, &page_rows),
        move |(layout, page_rows)| {
            let seen = *scroller.scroll().read();
            let whole = Scroll {
                content: layout.total(),
                ..seen
            };
            whole.near_end(layout.page(page_rows))
        },
    ));
    // The newest handler, without its being a reason to report again.
    let mut handler = use_hook(|| CopyValue::new(near_end));
    handler.set(near_end);
    let len = layout.len();
    let total = sought.map(|sought| sought.total);
    use_effect(use_reactive((&len, &total), move |(len, _)| {
        let close = near();
        let short = match sought {
            Some(mut sought) if *sought.seeking.peek() => {
                if len >= sought.total {
                    sought.seeking.set(false);
                    sought.last_listed.call(());
                } else {
                    sought.await_page.call(());
                }
                len < sought.total
            }
            Some(_) | None => close,
        };
        if let (true, Some(near_end)) = (short, *handler.peek()) {
            near_end.call(());
        }
    }));
}
