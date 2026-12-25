//! The app's handle on its surface: the geometry reads it needs to draw its own caret and
//! selection, and to place its `/` and `@` menus at the caret.

use crate::focus::soon::focus_soon;
use crate::host::document::{DocumentHost, use_document_host};
use crate::host::measure::Measured;
use crate::host::parts::EditHost;
use crate::host::position::{TextPosition, TextRange};
use crate::host::probe::Probe;
use dioxus::prelude::*;
use std::rc::Rc;
use ui_core::geometry::units::{Point, Px, Rect};

/// Which way a page goes ([`EditHandle::page_from`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Page {
    /// Page Up: toward the start.
    Up,
    /// Page Down: toward the end.
    Down,
}

/// A handle on one `EditSurface`: pass it as the surface's `handle`, then read geometry from a
/// handler or a task.
///
/// Each read answers [`Probe::Busy`] while the renderer holds the document (ask again next frame)
/// and [`Probe::Unknown`] before the surface mounts, with no host, or where nothing addressable is.
/// Geometry is the last laid-out frame's: after a change to the text, a read answers for the text
/// as it was drawn, one frame late. To draw a caret in the same frame as the text it follows, use
/// [`use_caret_rect`](crate::edit::caret::use_caret_rect) instead of reading
/// [`caret_rect`](EditHandle::caret_rect) after the change.
#[derive(Debug, Clone, Copy)]
pub struct EditHandle {
    element: Signal<Option<Rc<MountedData>>>,
    /// The surface's own focus and blur, set as it mounts: a programmatic focus does what a
    /// press does.
    hooks: Signal<Option<SurfaceHooks>>,
    /// The host, read once where the handle is made, so a read needs no scope of its own.
    host: HostSlot,
}

/// The document's host, held where a handle can copy it.
#[derive(Clone, Copy)]
struct HostSlot(CopyValue<Rc<dyn DocumentHost>>);

impl std::fmt::Debug for HostSlot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("HostSlot")
    }
}

/// What the surface does to take or give up the keyboard: the same as a press or a blur.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SurfaceHooks {
    /// Focus the surface, then tell it (`on_focus` In, the IME on, the IME's target).
    pub(crate) focus: EventHandler<()>,
    /// Take the keyboard away, then tell it (`on_focus` Out, the IME off).
    pub(crate) blur: EventHandler<()>,
}

/// The same handle is the same surface.
impl PartialEq for EditHandle {
    fn eq(&self, other: &Self) -> bool {
        self.element == other.element
    }
}

/// A handle owned by the calling component.
#[must_use]
pub fn use_edit_handle() -> EditHandle {
    EditHandle {
        element: use_signal(|| None),
        hooks: use_signal(|| None),
        host: HostSlot(use_hook(|| CopyValue::new(use_document_host()))),
    }
}

impl EditHandle {
    /// The surface's element as a signal, so a hook can follow its mounting.
    pub(crate) fn element(&self) -> Signal<Option<Rc<MountedData>>> {
        self.element
    }

    /// The document's host.
    pub(crate) fn document(&self) -> Rc<dyn DocumentHost> {
        self.host.0.peek().clone()
    }

    /// The surface's element, once mounted; the surface sets it.
    pub(crate) fn set(&self, element: Rc<MountedData>, hooks: SurfaceHooks) {
        let mut slot = self.element;
        slot.set(Some(element));
        let mut surface = self.hooks;
        surface.set(Some(hooks));
    }

    /// The text position under `at`.
    #[must_use]
    pub fn hit_test(&self, at: Point) -> Probe<TextPosition> {
        self.with(|edit, element| edit.hit_test(element, at))
    }

    /// The caret's box at `position`: `--caret-w` wide from the insertion point, its line's
    /// height, in the **last laid-out frame**: right after the text changed it still answers for
    /// the old text. For scroll-into-view and popovers; a drawn caret wants
    /// [`use_caret_rect`](crate::edit::caret::use_caret_rect).
    #[must_use]
    pub fn caret_rect(&self, position: &TextPosition) -> Probe<Rect> {
        self.with(|edit, element| edit.caret_rect(element, position))
    }

    /// The boxes `range` covers: one per line of text, one per whole atom, in the **last
    /// laid-out frame**; a drawn selection wants
    /// [`use_selection_rects`](crate::edit::selection::use_selection_rects).
    #[must_use]
    pub fn selection_rects(&self, range: &TextRange) -> Probe<Vec<Rect>> {
        self.with(|edit, element| edit.selection_rects(element, range))
    }

    /// Where Page Up or Page Down takes a caret at `from`: the position a screenful above or
    /// below it, at its x, less one line so that a line stays in sight. Past the first or last
    /// line it is that line's nearest position. The surface hands the two keys to the app as it
    /// does every key; the app, which owns the caret, moves it here and scrolls it into view.
    #[must_use]
    pub fn page_from(&self, from: &TextPosition, page: Page) -> Probe<TextPosition> {
        self.with(|edit, element| {
            let caret = match edit.caret_rect(element, from) {
                Probe::Found(caret) => caret,
                Probe::Busy => return Probe::Busy,
                Probe::Unknown => return Probe::Unknown,
            };
            let height = match edit.visible_height(element) {
                Probe::Found(height) => height,
                Probe::Busy => return Probe::Busy,
                Probe::Unknown => return Probe::Unknown,
            };
            let line = caret.size.height.0.max(1.0);
            let far = (height.0 - line).max(line);
            let down = match page {
                Page::Up => -far,
                Page::Down => far,
            };
            edit.hit_test(
                element,
                Point {
                    x: caret.origin.x,
                    y: Px(caret.origin.y.0 + line / 2.0 + down),
                },
            )
        })
    }

    /// The surface's own border box, in the same coordinates as the other reads: an app draws
    /// its caret layer inside the surface's container at `caret_rect - bounds`.
    #[must_use]
    pub fn bounds(&self) -> Probe<Rect> {
        let host = self.host.0.peek().clone();
        match self
            .element
            .try_peek()
            .ok()
            .and_then(|element| element.clone())
        {
            Some(element) => match host.geometry().measure(&element) {
                Measured::At(rect) => Probe::Found(rect),
                Measured::Busy => Probe::Busy,
                Measured::Unknown => Probe::Unknown,
            },
            None => Probe::Unknown,
        }
    }

    /// Give the surface the keyboard, a frame later if the document is busy, exactly as a press
    /// does: `on_focus` hears [`EditFocus::In`](crate::edit::pointer::EditFocus), the IME is switched on and
    /// the surface becomes its target.
    pub fn focus(&self) {
        match self.hooks.try_peek().ok().and_then(|hooks| *hooks) {
            Some(hooks) => hooks.focus.call(()),
            None => {
                if let Some(element) = self.element.try_peek().ok().and_then(|e| e.clone()) {
                    focus_soon(element);
                }
            }
        }
    }

    /// Take the keyboard away from the surface: `on_focus` hears
    /// [`EditFocus::Out`](crate::edit::pointer::EditFocus), an open composition ends and the IME is switched
    /// off, as at a real blur.
    pub fn blur(&self) {
        if let Some(hooks) = self.hooks.try_peek().ok().and_then(|hooks| *hooks) {
            hooks.blur.call(());
        }
    }

    fn with<T>(&self, read: impl FnOnce(&dyn EditHost, &MountedData) -> Probe<T>) -> Probe<T> {
        let host = self.host.0.peek().clone();
        let Some(edit) = host.edit() else {
            return Probe::Unknown;
        };
        match self
            .element
            .try_peek()
            .ok()
            .and_then(|element| element.clone())
        {
            Some(element) => read(edit, &element),
            None => Probe::Unknown,
        }
    }
}
