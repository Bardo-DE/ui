//! A scroller's scroll state, as a value the owner reads and moves.
//!
//! The model is a [`Scroll`] in a signal. It follows the document: the element's `onscroll`
//! updates the offset the frame it moves (a wheel, a drag), and the host's frame phase publishes
//! the observed state after each layout, which also covers scrolls the document makes without an
//! event. It leads the document only for scrolls the owner asks for: those update the model at
//! once and queue one write for the frame phase, so asking twice for the same place writes once.

use crate::host::document::{DocumentHost, use_document_host};
use crate::host::measure::MountedRef;
use crate::host::narrow;
use crate::host::phase::{Observe, Observed, PhaseWrite, Watch};
use dioxus::prelude::*;
use std::rc::Rc;
use ui_core::geometry::scroll::{Scroll, ScrollSpan};
use ui_core::geometry::units::Px;

/// The scroll state of one [`Scroller`](crate::components::controls::scroller::view::Scroller),
/// made by [`use_scroller`] in the component that owns the list and handed to the scroller.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrollerRef {
    scroll: Signal<Scroll>,
    node: Signal<Option<MountedRef>>,
    /// An offset asked for before the element mounted: written once it has.
    asked: Signal<Option<Px>>,
    host: CopyValue<HostRef>,
}

/// The document host, as a value a `Copy` handle can hold.
#[derive(Clone)]
struct HostRef(Rc<dyn DocumentHost>);

impl std::fmt::Debug for HostRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("HostRef")
    }
}

/// A scroller's state, observed through the host's frame phase for as long as the calling
/// component lives.
pub fn use_scroller() -> ScrollerRef {
    let host = use_document_host();
    let scroll = use_signal(Scroll::default);
    let node = use_signal(|| None::<MountedRef>);
    let asked = use_signal(|| None::<Px>);
    let seen = use_signal(|| None::<Scroll>);
    let mut watch = use_signal(|| None::<Watch>);
    let handle = ScrollerRef {
        scroll,
        node,
        asked,
        host: use_hook({
            let host = Rc::clone(&host);
            move || CopyValue::new(HostRef(host))
        }),
    };
    use_effect(move || {
        let Some(mounted) = node() else {
            watch.set(None);
            return;
        };
        match host.geometry().observe(&mounted.0, Observe::Scroll(seen)) {
            Observed::Watching(found) => watch.set(Some(found)),
            Observed::Unsupported => watch.set(None),
        }
        handle.flush_asked();
    });
    let away = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        if let Some(observed) = seen() {
            handle.follow(observed, away);
        }
    });
    handle
}

impl ScrollerRef {
    /// The scroll state: where the content is, what shows, how long it is.
    #[must_use]
    pub fn scroll(&self) -> ReadSignal<Scroll> {
        self.scroll.into()
    }

    /// Scroll to `offset`, kept in range once the scroller has been measured.
    pub fn scroll_to(&self, offset: Px) {
        let now = *self.scroll.peek();
        let next = if now.viewport.0 > 0.0 {
            now.to(offset)
        } else {
            Scroll {
                offset: Px(offset.0.max(0.0)),
                ..now
            }
        };
        if next.offset == now.offset {
            return;
        }
        let mut scroll = self.scroll;
        scroll.set(next);
        self.write(next.offset);
    }

    /// [`ScrollerRef::reveal`] in content that is now `content` long, as [`ScrollerRef::by_in`].
    pub(crate) fn reveal_in(&self, span: ScrollSpan, content: Px) {
        let now = *self.scroll.peek();
        let at = ui_core::geometry::scroll::nearest_scroll(now.offset.0, now.viewport.0, span);
        self.by_in(Px(at - now.offset.0), content);
    }

    /// What the document shows after a layout. A scroller whose box is gone (its pane is away)
    /// reports nothing to show and has lost its offset: the model keeps the place, and writes it
    /// back when the box returns.
    fn follow(&self, observed: Scroll, mut away: CopyValue<bool>) {
        let held = *self.scroll.peek();
        if observed.viewport.0 <= 0.0 && held.viewport.0 > 0.0 {
            away.set(true);
            return;
        }
        let mut scroll = self.scroll;
        if *away.peek() {
            away.set(false);
            if observed.offset != held.offset {
                scroll.set(Scroll {
                    offset: held.offset,
                    ..observed
                });
                self.write(held.offset);
                return;
            }
        }
        if held != observed {
            scroll.set(observed);
        }
    }

    /// Scroll `delta` further, negative going back.
    pub fn by(&self, delta: Px) {
        let now = *self.scroll.peek();
        self.scroll_to(now.offset + delta);
    }

    /// Scroll `delta` further in content that is now `content` long: the content the signal
    /// holds is the last one observed, which a change of the rows has already outgrown, so the
    /// range the offset is kept in is the new one.
    pub(crate) fn by_in(&self, delta: Px, content: Px) {
        let now = *self.scroll.peek();
        let next = Scroll { content, ..now }.by(delta);
        if next == now {
            return;
        }
        let mut scroll = self.scroll;
        scroll.set(next);
        self.write(next.offset);
    }

    /// Scroll the least that shows `span`.
    pub fn reveal(&self, span: ScrollSpan) {
        let now = *self.scroll.peek();
        self.scroll_to(Px(ui_core::geometry::scroll::nearest_scroll(
            now.offset.0,
            now.viewport.0,
            span,
        )));
    }

    /// Scroll the least that shows row `index` of rows `pitch` apart.
    pub fn reveal_row(&self, index: usize, pitch: Px) {
        self.reveal(ScrollSpan {
            start: narrow::count_f32(index) * pitch.0,
            length: pitch.0,
        });
    }

    /// The element mounted.
    pub(crate) fn attach(&self, element: MountedRef) {
        let mut node = self.node;
        node.set(Some(element));
    }

    /// The element scrolled itself to `offset`: the model follows.
    pub(crate) fn heard(&self, offset: Px) {
        let mut scroll = self.scroll;
        if scroll.peek().offset != offset {
            scroll.with_mut(|scroll| scroll.offset = offset);
        }
    }

    /// Queue the write for the frame phase, or keep it until the element mounts.
    fn write(&self, offset: Px) {
        let mut asked = self.asked;
        let Some(mounted) = self.node.peek().clone() else {
            asked.set(Some(offset));
            return;
        };
        asked.set(None);
        self.host
            .peek()
            .0
            .geometry()
            .write(&mounted.0, PhaseWrite::ScrollTo(offset));
    }

    /// Write what was asked for before the element mounted.
    fn flush_asked(&self) {
        let waiting = *self.asked.peek();
        if let Some(offset) = waiting {
            self.write(offset);
        }
    }
}
