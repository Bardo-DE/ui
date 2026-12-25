//! Drawing the command palette's groups: each group's `SectionHeader` with its
//! action, then its rows as menu rows or its emoji grid, every row, cell and action reporting by
//! its stop number (`palette_stops`). Split from `command_palette`.

use crate::components::lists::emoji_grid::grid::{CellEvents, draw_cells, grid_style};
use crate::components::lists::item_id::{Identified, item_id};
use crate::components::lists::row::row::{Row, RowMounted};
use crate::components::lists::row::size::RowSize;
use crate::components::lists::section_header::{HeaderAction, SectionHeader};
use crate::components::menus::alive::Alive;
use crate::components::menus::palette::palette_motion::ListMotion;
use crate::components::menus::palette::palette_stops::{Body, ShownGroup};
use crate::host::event_point::pointer_point;
use dioxus::prelude::*;
use ui_core::geometry::units::Point;
use ui_core::vocab::RowState;

/// What the drawn stops report, by stop number.
#[derive(Clone)]
pub(crate) struct StopEvents {
    /// Whether the palette is still up: a row mounts after it may be gone.
    pub alive: Alive,
    /// A click on a row or a cell.
    pub pick: EventHandler<usize>,
    /// The pointer moved over a row or a cell, to this point in client coordinates.
    pub point: EventHandler<(usize, Point)>,
    /// A row's or a cell's element mounted.
    pub mounted: EventHandler<(usize, MountedEvent)>,
    /// A header action's element mounted (it reports no rect, but is kept in view).
    pub action_mounted: EventHandler<(usize, MountedEvent)>,
    /// A header action was clicked (before it runs).
    pub action_ran: EventHandler<()>,
    /// The rows' height: the palette's are `Palette`, a popover's list `Compact`.
    pub size: RowSize,
    /// What the ids of the rows start with, for the field's `aria-activedescendant`.
    pub stops: String,
}

/// Every drawn group, the stop `current` highlighted, each group's rows playing their part in
/// `motion`.
pub(crate) fn draw_groups<T>(
    shown: &[ShownGroup<'_, T>],
    current: usize,
    events: &StopEvents,
    motion: &ListMotion,
) -> Element {
    let drawn: Vec<Element> = shown
        .iter()
        .map(|group| draw_group(group, current, events, motion))
        .collect();
    rsx! {
        for (key , group) in drawn.into_iter().enumerate() {
            Fragment { key: "{key}", {group} }
        }
    }
}

/// One group: its header, then its rows or its grid.
#[expect(
    clippy::too_many_lines,
    reason = "one `rsx!` tree whose handlers are written where they apply"
)]
fn draw_group<T>(
    shown: &ShownGroup<'_, T>,
    current: usize,
    events: &StopEvents,
    motion: &ListMotion,
) -> Element {
    // The row handlers outlive this call, so each row takes its own copy of the events.
    let events = events.clone();
    let first = shown.first;
    let local = current.checked_sub(first);
    let (body, size) = match &shown.body {
        Body::Rows(rows) => {
            let size = rows.len();
            let motion = motion.rows_of(&shown.group.title);
            let drawn: Vec<Element> = rows
                .iter()
                .enumerate()
                .map(|(at, marked)| {
                    let row = marked.row;
                    let (clicked, pointed, mounted) = (
                        events.alive.clone(),
                        events.alive.clone(),
                        events.alive.clone(),
                    );
                    let state = RowState {
                        selection: Some(at) == local,
                        availability: row.availability,
                        ..RowState::default()
                    };
                    let id = item_id(&events.stops, first + at);
                    rsx! {
                        Identified { key: "{at}", id, Row {
                            leading: row.leading.clone(),
                            title: row.title.clone(),
                            marks: marked.marks.clone(),
                            detail: row.detail.clone(),
                            accessory: row.accessory.clone(),
                            chord: row.chord.clone(),
                            shape: row.shape.clone(),
                            action: row.action.clone(),
                            state,
                            size: events.size,
                            motion: motion.of(at),
                            onclick: move |_| {
                                clicked.run(|| events.pick.call(first + at));
                            },
                            onpointermove: move |event: PointerEvent| {
                                let to = pointer_point(&event);
                                pointed.run(|| events.point.call((first + at, to)));
                            },
                            onmounted: {
                                RowMounted::new(move |event: MountedEvent| {
                                    mounted.run(|| events.mounted.call((first + at, event)));
                                })
                            },
                        } }
                    }
                })
                .collect();
            (rsx! { {drawn.into_iter()} }, size)
        }
        Body::Grid(grid) => {
            let (picked, pointed, mounted) = (
                events.alive.clone(),
                events.alive.clone(),
                events.alive.clone(),
            );
            let cells = draw_cells(
                &grid.cells,
                local,
                CellEvents {
                    pick: EventHandler::new(move |at: usize| {
                        picked.run(|| events.pick.call(first + at));
                    }),
                    point: EventHandler::new(move |(at, to): (usize, Point)| {
                        pointed.run(|| events.point.call((first + at, to)));
                    }),
                    mounted: Some(EventHandler::new(
                        move |(at, event): (usize, MountedEvent)| {
                            mounted.run(|| events.mounted.call((first + at, event)));
                        },
                    )),
                },
            );
            let body = rsx! {
                div {
                    class: "ds-emoji-grid ds-emoji-text",
                    role: "grid",
                    "aria-label": "{shown.group.title}",
                    style: grid_style(grid.columns, grid.cell),
                    {cells}
                }
            };
            (body, grid.cells.len())
        }
    };
    let action_selection = Some(first + size) == Some(current);
    // An untitled group with no action has no header band to draw.
    let header = (!shown.group.title.is_empty() || shown.group.action.is_some()).then(|| {
        rsx! {
        SectionHeader {
            title: shown.group.title.clone(),
            actions: shown.group.action.clone().into_iter().map(|(label, run)| {
                let (ran, action_mounted) = (events.alive.clone(), events.alive.clone());
                let booked = EventHandler::new(move |()| {
                    ran.run(|| {
                        events.action_ran.call(());
                        run.call(());
                    });
                });
                HeaderAction {
                    selection: action_selection,
                    onmounted: Some(EventHandler::new(move |event: MountedEvent| {
                        action_mounted.run(|| events.action_mounted.call((first + size, event)));
                    })),
                    ..HeaderAction::new(label, booked)
                }
            }).collect::<Vec<_>>(),
        }
        }
    });
    rsx! {
        {header}
        {body}
    }
}
