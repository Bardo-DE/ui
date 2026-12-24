//! The last pointer position the document was fed.

use blitz_traits::events::{BlitzPointerEvent, MouseEventButton, UiEventData};

/// The last pointer event with a position that the document was fed, as a move to feed again.
#[derive(Debug, Clone, Default)]
pub enum LastMove {
    /// No pointer on the surface, or it left: nothing to feed again.
    #[default]
    Unknown,
    At(BlitzPointerEvent),
}

/// The record after the document is fed `event`.
///
/// A move is kept as it is; a press or release
/// is kept as a move at its point with the buttons it left held, so the move fed again carries
/// the buttons that are down now.
#[must_use]
pub fn remember(last: LastMove, event: &UiEventData) -> LastMove {
    match event {
        UiEventData::PointerMove(moved) => LastMove::At(moved.clone()),
        UiEventData::PointerDown(changed) | UiEventData::PointerUp(changed) => {
            LastMove::At(BlitzPointerEvent {
                button: MouseEventButton::Main,
                ..changed.clone()
            })
        }
        _ => last,
    }
}
