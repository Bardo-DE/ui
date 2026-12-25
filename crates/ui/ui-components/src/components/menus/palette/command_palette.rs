//! `CommandPalette`: "the same menu, just bigger and centred" (design/04-COMPONENTS.md section 25).
//!
//! A search `TextField` over an embedded Rich menu. Keys come from the search field
//! (design/06-INTERACTIONS.md section 2.3): Up and Down move the selection CLAMPED, Enter closes
//! and then runs the selection, Escape closes the topmost layer only; every key then reaches
//! the caller's `onkey` as the event itself, so the caller can `prevent_default` a key it takes. Ranking and grouping are the consumer's
//! (section 11); the palette marks the query in each title with the same fuzzy matcher. The
//! palette lists what it is given flat: a submenu parent is drawn with its chevron but runs
//! nothing, and a disabled item is drawn and skipped as in a menu.
//!
//! Groups are rows or an emoji grid, each under its `SectionHeader`, whose
//! trailing action ("Show More") is a stop of the cursor after the group's last row
//! (`palette_stops`). A caller may claim a key before anything else reads it, knowing where the
//! caret is (`claim`), and may set a pane beside the results (`aside`).
//!
//! It is hosted two ways ([`CommandPaletteHost`]): over the window on a scrim that closes on a
//! pointer down outside the card, or embedded in a surface of its own (a shell launcher's
//! panel), where it draws no scrim and its card fills its container. A
//! caller may keep it mounted and say whether it is `shown` (`palette_shown`).

use crate::components::menus::alive::use_alive;
use crate::components::menus::palette::palette_body::{StopEvents, draw_groups};
use crate::components::menus::palette::palette_claim::FieldKey;
use crate::components::menus::palette::palette_close::PaletteClose;
use crate::components::menus::palette::palette_group::PaletteGroups;
use crate::components::menus::palette::palette_lines::{PaletteKey, palette_key};
use crate::components::menus::palette::palette_motion::{Book, use_action_book, use_list_motion};
use crate::components::menus::palette::palette_reveal::{Reveal, use_reveal};
use crate::components::menus::palette::palette_rows::{SelectedLine, use_revision, use_row_rects};
use crate::components::menus::palette::palette_select::{PaletteSelection, use_palette_selection};
use crate::components::menus::palette::palette_shown::{Change, Showing, use_showing};
use crate::components::menus::palette::palette_stops::{
    Run, Travel, grid_spans, run_of, shown_groups, stops, travel,
};
use crate::root::pointer_trail::{moved_to, use_pointer_trail};
use base_words::Word;
use ui_core::vocab::{Dismiss, shown_word};
use ui_motion::anim::Anim;

use crate::components::fields::text_field::TextField;
use crate::components::fields::text_field_focus::FieldFocus;
use crate::components::fields::text_field_model::FieldKind;
use crate::components::lists::item_id::{item_id, use_items_id};
use crate::components::lists::row::size::RowSize;
use crate::components::menus::palette::palette_host::CommandPaletteHost;
use crate::components::menus::palette::palette_host::{card_corner, hosted};
use crate::components::menus::palette::palette_motion::PaletteHandle;
use crate::components::overlays::popover::{Float, Stacking, use_float};
use crate::focus::field::{FieldHandle, use_field_handle};
use crate::focus::request::{FocusRequest, use_focus_request};
use crate::host::caret::{Caret, InitialCaret};
use crate::host::document::{DocumentHost, use_document_host};
use crate::host::measure::MountedRef;
use dioxus::core::queue_effect;
use dioxus::prelude::*;
use ui_core::geometry::units::{Point, Px, Rect};
use ui_core::vocab::Availability;
use ui_style::tokens::{layer::ZLayer, shape::Corner};

/// The launcher's preview pane width (design/13 section 13.3.9, proposed): what `aside_width`
/// is when not given.
pub const ASIDE_WIDTH: Px = Px(360.0);

/// Search and commands. `host` says where it draws; `id`
/// goes on the card (a shell's blur region names it). `focus` hands the field the keyboard
/// again after something else took it (a menu that closed); the field always takes it as it
/// mounts.
///
/// `groups` are [`PaletteGroups`]: a `Vec<PaletteGroup<T>>` (rows or an emoji grid, each with an
/// optional header action). The cursor rests
/// on *stops*: each row, each emoji cell, and each header action, numbered in order with a
/// group's action after its last row or cell (`palette_stops`).
///
/// The selection is the palette's own unless `selected` is given, in which case it shows that
/// stop (clamped) and Up, Down and the pointer only ask for another through `on_select`.
/// Uncontrolled, `on_select` hears every change of the selection, a new query's reset to the
/// first stop included. `on_select_rect` hears the selected row's or cell's rect, in client
/// coordinates, whenever the selection or the element under it changes: what an actions menu
/// anchors to; it is never an empty rect (a row read before layout is read again), and a header
/// action reports none.
///
/// `claim` hears every key the field gets first, with the caret's place ([`FieldKey`]):
/// answering `true` (the key is taken) keeps the key from the palette, the field (its default is
/// prevented: a Space is not typed, a Right does not move the caret) and `onkey`. `onkey`
/// hears every key not claimed, after the palette has read it, as the event itself: call
/// `prevent_default` on a key the caller takes (Tab, Ctrl+K) so the document does not also act
/// on it (Tab would move the focus off the field).
///
/// `aside` is drawn beside the results, under the field, past a hairline divider, `aside_width`
/// wide: over the window the card widens by that much; in a surface the card still fills its
/// container, so the host widens the surface (bardo-shell's launcher panel) and the results column
/// narrows by it otherwise. Use it for a [`PreviewPane`](crate::components::lists::preview::pane::PreviewPane).
///
/// `shown` keeps the palette mounted while hidden: `Some(false)` lays out nothing and
/// leaves the layer stack, and each change to `Some(true)` replays the entrance,
/// empties the query (through `oninput`), goes back to the first stop and gives the field the
/// keyboard. `None` is always shown.
///
/// `initial_caret` is where the field's caret goes each time the palette gives it the keyboard
/// (as it mounts, as it is shown again, and when `focus` asks): after the query by default, as
/// Spotlight does, so a palette opened on a query reads Right as [`Caret::AtEnd`] at once.
/// A `focus` request that places the caret itself (`with_select_all`, `with_caret`) keeps
/// its own placement.
///
/// The list keeps the selected stop in view whoever moved it: it scrolls the least
/// that shows it, aligning it with the nearer edge, never centring it, and does not animate the
/// scroll. A stop the pointer selected is left where it is.
///
/// A group's own action (Show More, Show Less) plays section 5.4's group expand: the rows it adds
/// come in as roster rows do; the rows it removes go and what follows heals up by their height.
/// A result set replaces the last one in place, with no motion.
///
/// `trailing` is a control at the end of the search field's row (bardo-shell's Auto/Manual switch): the
/// row gives it its own room, so the field narrows and a long query is cut at the field's edge,
/// never run under it. Absent, the field is the whole row.
///
/// `corner` gives the card a squircle corner (`Corner::Squircle`, the launcher's) or another
/// radius; absent, it keeps `--r-panel`.
///
/// `handle` ([`use_palette_handle`]) lets a caller that runs a group's action itself (`bardo-shell debug
/// launcher-key enter`, a demo's own button — never the palette's own Enter or
/// click) still get Show More's rise or Show Less's heal: call its `mark_group_action(group)`
/// before making the change that follows. Absent, or the change turns out not to be that
/// group's, the change plays nothing, same as any other new result set.
#[component]
pub fn CommandPalette<T: Clone + PartialEq + 'static>(
    label: String,
    placeholder: String,
    query: String,
    tokens: Vec<String>,
    #[props(into)] groups: PaletteGroups<T>,
    empty: String,
    oninput: EventHandler<String>,
    onpick: EventHandler<T>,
    onclose: EventHandler<PaletteClose>,
    #[props(default)] host: CommandPaletteHost,
    #[props(default)] id: Option<String>,
    #[props(default)] focus: Option<FocusRequest>,
    #[props(default)] selected: Option<usize>,
    #[props(default)] on_select: Option<EventHandler<usize>>,
    #[props(default)] on_select_rect: Option<EventHandler<Rect>>,
    #[props(default)] onkey: Option<EventHandler<KeyboardEvent>>,
    #[props(default)] claim: Option<Callback<FieldKey, bool>>,
    #[props(default)] shown: Option<bool>,
    #[props(default)] corner: Option<Corner>,
    #[props(default)] aside: Option<Element>,
    #[props(default)] trailing: Option<Element>,
    #[props(default = ASIDE_WIDTH)] aside_width: Px,
    #[props(default)] initial_caret: InitialCaret,
    #[props(default)] handle: Option<PaletteHandle>,
) -> Element {
    let float = use_float(ZLayer::Palette, Stacking::Layer(Dismiss::Semitransient));
    let alive = use_alive();
    let showing = use_showing(shown, Anim::PeekIn);
    let selection = use_palette_selection(&query, selected, on_select);
    // A move that reaches a row without the pointer moving (the layout changed under a still
    // pointer, as when a menu over the rows closes) selects nothing (`PointerTrail`).
    let trail = use_pointer_trail();
    let rects = use_row_rects(on_select_rect);
    let in_view = use_reveal();
    let own_actions = use_action_book();
    let actions = handle.map_or(own_actions, PaletteHandle::book);
    let key = groups.key();
    let revision = use_revision(&(tokens.clone(), key.clone()));
    let own_focus = use_focus_request();
    let handle = use_field_handle();
    let document = use_hook(use_document_host);
    let request = landing(focus.unwrap_or(own_focus), initial_caret);
    let shown_groups = shown_groups(&groups.0, &query);
    let motion = use_list_motion(
        &key,
        &shown_groups,
        Book {
            actions,
            stops: in_view,
        },
    );
    let all = stops(&shown_groups);
    let grids = grid_spans(&shown_groups);
    let live: Vec<Availability> = all
        .iter()
        .map(super::palette_stops::Stop::availability)
        .collect();
    let count = all.len();
    let current = selection.current(count);
    let stop_ids = use_items_id();
    let at_line = (count > 0).then_some(SelectedLine {
        choice: current,
        line: current,
    });
    selection.report(current, count);
    rects.follow(at_line, revision);
    in_view.follow(at_line.map(|at| at.choice), revision);
    follow_showing(
        showing,
        Turn {
            float,
            selection: selection.clone(),
            rects,
            reveal: in_view,
            oninput,
            request,
        },
    );
    let run = {
        let all = all.clone();
        move |index: usize| match run_of(all.get(index)) {
            Run::Pick(value, keep_open) => {
                if !keep_open {
                    onclose.call(PaletteClose::Pick);
                }
                onpick.call(value);
            }
            Run::Action(action) => {
                actions.ran();
                action.call(());
            }
            Run::Nothing => {}
        }
    };
    let field_key = {
        let run = run.clone();
        let live = live.clone();
        let selection = selection.clone();
        move |event: KeyboardEvent| {
            if let Some(claim) = claim {
                let caret = caret_of(document.as_ref(), handle);
                let key = FieldKey {
                    event: event.clone(),
                    caret,
                };
                if claim.call(key) {
                    event.prevent_default();
                    return;
                }
            }
            match palette_key(&event.key()) {
                Some(PaletteKey::Move(step)) => {
                    if let Some(next) = travel(current, Travel::Vertical(step), &live, &grids) {
                        selection.select(next);
                    }
                }
                Some(PaletteKey::Side(step)) => {
                    if let Some(next) = travel(current, Travel::Side(step), &live, &grids) {
                        event.prevent_default();
                        selection.select(next);
                    }
                }
                Some(PaletteKey::Run) => run(current),
                Some(PaletteKey::Close) if float.takes_escape() => {
                    onclose.call(PaletteClose::Escape);
                }
                Some(PaletteKey::Close) | None => {}
            }
            if let Some(onkey) = onkey {
                onkey.call(event);
            }
        }
    };
    let body = if count == 0 {
        rsx! {
            div { class: "ds-palette-empty", "{empty}" }
        }
    } else {
        draw_groups(
            &shown_groups,
            current,
            &StopEvents {
                alive: alive.clone(),
                pick: EventHandler::new(run),
                point: EventHandler::new({
                    let live = live.clone();
                    let selection = selection.clone();
                    move |(index, to): (usize, Point)| {
                        let moved = moved_to(trail, to);
                        let enabled = live.get(index) == Some(&Availability::Enabled);
                        if moved && enabled && index != current {
                            in_view.pointed(index, revision);
                            selection.select(index);
                        }
                    }
                }),
                mounted: onmounted_stop(rects, in_view, at_line, revision),
                action_mounted: EventHandler::new(move |(index, event): (usize, MountedEvent)| {
                    in_view.stop_mounted(index, MountedRef(event.data()));
                }),
                action_ran: EventHandler::new(move |()| actions.ran()),
                size: RowSize::Palette,
                stops: stop_ids.clone(),
            },
            &motion,
        )
    };
    let field = if showing.seen {
        FieldFocus::Controlled(request)
    } else {
        FieldFocus::Manual
    };
    let side = aside.map(|pane| {
        rsx! {
            div {
                class: "ds-palette-aside",
                style: "width:{aside_width.0}px",
                {pane}
            }
        }
    });
    let widened = side.as_ref().map(|_| "shown");
    let card_style = card_style(corner, side.as_ref().map(|_| aside_width));
    let search = rsx! {
        TextField {
            active_item: Some(item_id(&stop_ids, current)),
            label: label.clone(),
            value: query.clone(),
            placeholder,
            tokens,
            oninput,
            onkey: field_key,
            focus: field,
            handle: Some(handle),
            kind: FieldKind::Search,
            bezeled: false,
        }
    };
    let row = match trailing {
        Some(trailing) => rsx! {
            div { class: "ds-palette-head",
                {search}
                span { class: "ds-palette-trailing", {trailing} }
            }
        },
        None => search,
    };
    let card = rsx! {
        div {
            class: "ds-palette",
            id,
            role: "dialog",
            "aria-label": "{label}",
            "data-host": host.slug(),
            "data-presence": showing.presence().slug(),
            "data-shown": shown_word(showing.shown),
            "data-pulse": showing.alias(),
            "data-corner": corner.and_then(Corner::attribute),
            "data-aside": widened,
            style: card_style,
            onpointerdown: move |event| event.stop_propagation(),
            {row}
            div {
                class: "ds-palette-list",
                role: "listbox",
                onmousedown: move |event| event.prevent_default(),
                style: motion.heal_style(),
                onmounted: move |event| in_view.list_mounted(MountedRef(event.data())),
                {body}
            }
            {side}
        }
    };
    hosted(host, &float, card, showing.shown, onclose)
}

/// A stop's element mounted: book it, report it if it is the selected one, and keep it in view.
fn onmounted_stop(
    rects: crate::components::menus::palette::palette_rows::RowRects,
    reveal: Reveal,
    at_line: Option<SelectedLine>,
    revision: crate::components::menus::palette::palette_rows::Revision,
) -> EventHandler<(usize, MountedEvent)> {
    EventHandler::new(move |(index, event): (usize, MountedEvent)| {
        reveal.stop_mounted(index, MountedRef(event.data()));
        rects.mounted(index, MountedRef(event.data()), at_line, revision);
    })
}

/// The card's inline style: its corner's, and the pane's width for the card to widen by.
fn card_style(corner: Option<Corner>, aside: Option<Px>) -> Option<String> {
    let corner = corner.map(card_corner);
    let aside = aside.map(|width| format!("--aside:{}px;", width.0));
    match (corner, aside) {
        (None, None) => None,
        (corner, aside) => Some(format!(
            "{}{}",
            corner.unwrap_or_default(),
            aside.unwrap_or_default()
        )),
    }
}

/// Where the field's caret is, through the host's read; `Unknown` without a field.
fn caret_of(host: &dyn DocumentHost, handle: FieldHandle) -> Caret {
    match handle.element() {
        Some(element) => host.caret().caret(&element),
        None => Caret::Unknown,
    }
}

/// The field's focus request with the caret placed at `caret`, unless the caller's request already
/// places it (`with_select_all`, `with_caret`).
fn landing(request: FocusRequest, caret: InitialCaret) -> FocusRequest {
    match request.caret() {
        Some(_) => request,
        None => request.with_caret(caret),
    }
}

/// What a change of `shown` acts on.
struct Turn {
    float: Float,
    selection: PaletteSelection,
    rects: crate::components::menus::palette::palette_rows::RowRects,
    reveal: Reveal,
    oninput: EventHandler<String>,
    request: FocusRequest,
}

/// After a render that showed or hid the palette: shown again, it rejoins the layer stack,
/// replays its entrance, reports its row afresh, starts over and takes the keyboard; hidden, it leaves the stack and drops a row read still waiting.
fn follow_showing(showing: Showing, turn: Turn) {
    match showing.change {
        Change::Stay => {}
        Change::Hide => queue_effect(move || {
            turn.float.withdraw();
            turn.rects.forget();
            turn.reveal.forget();
        }),
        Change::Show => queue_effect(move || {
            turn.float.rejoin();
            showing.replay();
            turn.rects.forget();
            turn.reveal.forget();
            turn.selection.reset();
            turn.oninput.call(String::new());
            turn.request.request();
        }),
    }
}
