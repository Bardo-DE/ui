//! What a `VirtualTable` decides, pure: which row a key moves the cursor to.

use crate::components::lists::list::keys::{ListKey, list_key};
use crate::components::lists::virtual_list::model::roved;
use crate::components::lists::virtual_table::outline::{ToggleReach, reach_of};
use crate::host::narrow;
use crate::stack::roving::{Rove, Step};
use dioxus::prelude::{Key, Modifiers, NamedKey};
use keymap::Platform;
use ui_core::command::holds_primary;
use ui_core::selection::PickHow;

/// What a key asks of a virtual table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TableKey {
    /// The cursor moves by a row, or to an end.
    Move(Rove),
    /// The cursor moves by a page.
    Page(Step),
    /// The row under the cursor is picked (Return or Space).
    Pick,
    /// The primary modifier with Down (Command-Down, Finder's Open): the row under the cursor is
    /// opened.
    Open,
    /// Right or Left in an outline: the cursor's branch opens or closes (`to`), and with Option
    /// held the whole subtree does.
    Disclose { to: bool, reach: ToggleReach },
}

/// Whether `modifiers` hold a modifier that makes a key a command and not a movement.
fn chorded(modifiers: Modifiers) -> bool {
    modifiers.intersects(Modifiers::CONTROL | Modifiers::ALT | Modifiers::META)
}

/// The table's reading of `key` on `platform`; `None` for a key it leaves alone. Letters are not
/// read: the rows are not at hand to match a label against. Shift alone still moves (and extends);
/// any other modifier makes the key the app's, so Command-Up (Enclosing Folder) goes on to the
/// app's keymap. The exceptions are the primary modifier with Down, Finder's Open, and Right and
/// Left, which open and close an outline's branch (Option widens them to the subtree).
pub(crate) fn table_key(key: &Key, modifiers: Modifiers, platform: Platform) -> Option<TableKey> {
    let to = match key {
        Key::Named(NamedKey::ArrowRight) => Some(true),
        Key::Named(NamedKey::ArrowLeft) => Some(false),
        _ => None,
    };
    let plain_or_option =
        !modifiers.intersects(Modifiers::CONTROL | Modifiers::META | Modifiers::SHIFT);
    if let (Some(to), true) = (to, plain_or_option) {
        return Some(TableKey::Disclose {
            to,
            reach: reach_of(modifiers),
        });
    }
    if chorded(modifiers) {
        let primary_alone = holds_primary(platform, modifiers)
            && !modifiers.intersects(Modifiers::SHIFT | Modifiers::ALT);
        return (primary_alone && *key == Key::Named(NamedKey::ArrowDown))
            .then_some(TableKey::Open);
    }
    match key {
        Key::Named(NamedKey::PageDown) => Some(TableKey::Page(Step::Down)),
        Key::Named(NamedKey::PageUp) => Some(TableKey::Page(Step::Up)),
        _ => match list_key(key, modifiers)? {
            ListKey::Move(rove) => Some(TableKey::Move(rove)),
            ListKey::Pick => Some(TableKey::Pick),
            ListKey::Page(_) | ListKey::Jump(_) => None,
        },
    }
}

/// Where the cursor goes from `at` among `len` rows for `key`, a page being `page` rows; `None`
/// for an empty table or a key that does not move it. The cursor stops at the ends. A page with
/// no cursor starts from the first row going down and the last going up.
pub(crate) fn target(at: Option<usize>, len: usize, key: TableKey, page: usize) -> Option<usize> {
    let last = len.checked_sub(1)?;
    let page = page.max(1);
    match key {
        TableKey::Move(rove) => roved(at, len, rove),
        TableKey::Page(Step::Down) => Some(at.map_or(0, |at| (at + page).min(last)).min(last)),
        TableKey::Page(Step::Up) => Some(at.map_or(last, |at| at.saturating_sub(page)).min(last)),
        TableKey::Pick | TableKey::Open | TableKey::Disclose { .. } => None,
    }
}

/// How many of `total` columns are really held in place when `asked` are: at least one column
/// is left to scroll, so a table of one column holds none.
pub(crate) fn held_columns(asked: usize, total: usize) -> usize {
    asked.min(total.saturating_sub(1))
}

/// How an arrow, Home, End, Page Up or Page Down reaches its row: with Shift it extends the
/// selection from its anchor, otherwise it replaces the selection.
pub(crate) fn key_how(modifiers: Modifiers) -> PickHow {
    if modifiers.contains(Modifiers::SHIFT) {
        PickHow::Extend
    } else {
        PickHow::Replace
    }
}

/// How many whole rows of `pitch` the viewport `height` shows, at least one.
pub(crate) fn page_rows(height: f32, pitch: f32) -> usize {
    if pitch > 0.0 && height.is_finite() {
        narrow::whole_usize((height / pitch).floor()).max(1)
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::{TableKey, ToggleReach, held_columns, key_how, page_rows, table_key, target};
    use crate::stack::roving::{Edge, Rove, Step};
    use dioxus::prelude::{Key, Modifiers, NamedKey};
    use keymap::Platform;
    use ui_core::selection::PickHow;

    #[test]
    fn the_cursor_moves_by_a_row_an_end_or_a_page_and_stops_at_the_ends() {
        // (cursor, rows, key, page, wanted)
        type Case = (Option<usize>, usize, TableKey, usize, Option<usize>);
        let down = TableKey::Move(Rove::Step(Step::Down));
        let up = TableKey::Move(Rove::Step(Step::Up));
        let end = TableKey::Move(Rove::Edge(Edge::Last));
        let page_down = TableKey::Page(Step::Down);
        let page_up = TableKey::Page(Step::Up);
        let cases: &[Case] = &[
            (None, 100, down, 10, Some(0)),
            (Some(5), 100, down, 10, Some(6)),
            (Some(99), 100, down, 10, Some(99)),
            (Some(5), 100, up, 10, Some(4)),
            (Some(5), 100, end, 10, Some(99)),
            (Some(5), 100, page_down, 10, Some(15)),
            (Some(95), 100, page_down, 10, Some(99)),
            (Some(5), 100, page_up, 10, Some(0)),
            (Some(50), 100, page_up, 10, Some(40)),
            (None, 100, page_down, 10, Some(0)),
            (None, 100, page_up, 10, Some(99)),
            (Some(5), 100, page_down, 0, Some(6)),
            (Some(150), 100, page_down, 10, Some(99)),
            (Some(0), 0, page_down, 10, None),
            (Some(3), 100, TableKey::Pick, 10, None),
        ];
        for &(at, len, key, page, want) in cases {
            assert_eq!(target(at, len, key, page), want, "{at:?} of {len} {key:?}");
        }
    }

    #[test]
    fn a_key_is_read_as_a_move_a_page_or_a_pick_and_letters_are_left_alone() {
        let cases: &[(Key, Option<TableKey>)] = &[
            (
                Key::Named(NamedKey::PageDown),
                Some(TableKey::Page(Step::Down)),
            ),
            (Key::Named(NamedKey::PageUp), Some(TableKey::Page(Step::Up))),
            (
                Key::Named(NamedKey::ArrowDown),
                Some(TableKey::Move(Rove::Step(Step::Down))),
            ),
            (
                Key::Named(NamedKey::Home),
                Some(TableKey::Move(Rove::Edge(Edge::First))),
            ),
            (Key::Named(NamedKey::Enter), Some(TableKey::Pick)),
            (Key::Character(" ".to_owned()), Some(TableKey::Pick)),
            (Key::Character("a".to_owned()), None),
            (Key::Named(NamedKey::Tab), None),
            (
                Key::Named(NamedKey::ArrowRight),
                Some(TableKey::Disclose {
                    to: true,
                    reach: ToggleReach::Row,
                }),
            ),
            (
                Key::Named(NamedKey::ArrowLeft),
                Some(TableKey::Disclose {
                    to: false,
                    reach: ToggleReach::Row,
                }),
            ),
        ];
        for (key, want) in cases {
            let read = table_key(key, Modifiers::empty(), Platform::MacOs);
            assert_eq!(read, *want, "{key:?}");
        }
    }

    #[test]
    fn a_modified_arrow_is_the_apps_except_shift_and_the_primary_modifier_with_down() {
        let mac = Platform::MacOs;
        let down = Key::Named(NamedKey::ArrowDown);
        let up = Key::Named(NamedKey::ArrowUp);
        let (home, page_down, enter) = (
            Key::Named(NamedKey::Home),
            Key::Named(NamedKey::PageDown),
            Key::Named(NamedKey::Enter),
        );
        let step_down = Some(TableKey::Move(Rove::Step(Step::Down)));
        let right = Key::Named(NamedKey::ArrowRight);
        let option_right = Some(TableKey::Disclose {
            to: true,
            reach: ToggleReach::Subtree,
        });
        // (key, modifiers, wanted)
        let cases: &[(&Key, Modifiers, Option<TableKey>)] = &[
            (&down, Modifiers::SHIFT, step_down),
            (&down, Modifiers::META, Some(TableKey::Open)),
            (&up, Modifiers::META, None),
            (&down, Modifiers::META | Modifiers::SHIFT, None),
            (&down, Modifiers::ALT, None),
            (&down, Modifiers::CONTROL, None),
            (&home, Modifiers::META, None),
            (&page_down, Modifiers::ALT, None),
            (&enter, Modifiers::META, None),
            (&right, Modifiers::ALT, option_right),
            (&right, Modifiers::META, None),
            (&right, Modifiers::SHIFT, None),
        ];
        for &(key, modifiers, want) in cases {
            assert_eq!(
                table_key(key, modifiers, mac),
                want,
                "{key:?} {modifiers:?}"
            );
        }
    }

    #[test]
    fn a_page_is_the_whole_rows_the_viewport_shows() {
        // (viewport height, pitch, wanted)
        let cases = [
            (168.0, 32.0, 5),
            (160.0, 32.0, 5),
            (10.0, 32.0, 1),
            (0.0, 32.0, 1),
            (100.0, 0.0, 1),
            (f32::NAN, 32.0, 1),
        ];
        for (height, pitch, want) in cases {
            assert_eq!(page_rows(height, pitch), want, "{height} over {pitch}");
        }
    }

    #[test]
    fn at_least_one_column_is_left_to_scroll_and_shift_extends() {
        // (asked, columns, held)
        let cases = [
            (0, 5, 0),
            (2, 5, 2),
            (5, 5, 4),
            (9, 5, 4),
            (2, 1, 0),
            (2, 0, 0),
        ];
        for (asked, total, held) in cases {
            assert_eq!(held_columns(asked, total), held, "{asked} of {total}");
        }
        assert_eq!(key_how(Modifiers::SHIFT), PickHow::Extend);
        assert_eq!(key_how(Modifiers::SHIFT | Modifiers::ALT), PickHow::Extend);
        assert_eq!(key_how(Modifiers::empty()), PickHow::Replace);
        assert_eq!(key_how(Modifiers::CONTROL), PickHow::Replace);
    }
}
