//! Sheet: the panel a window or the shell puts up to ask for something (design/30 section 2.5,
//! `NSWindow` sheet).
//!
//! It slides down from the top, dims nothing (macOS has no scrim; a host that wants the click
//! outside caught draws its own catcher) and takes Escape. Tab and Shift+Tab stay inside it.
//!
//! A [`SheetModality::Modal`] sheet (an alert's) also lets nothing behind it take a press or a
//! wheel turn until it is gone: a catcher that does nothing covers the root under it, and a modal
//! sheet shown over another covers that one the same way.
//!
//! [`Attach::Window`] hangs it from the top edge of its root; [`Attach::Within`] from the top edge
//! of one pane, as a document's sheet hangs from its own titlebar; [`Attach::Centre`] centres it,
//! as the shell's app-modal dialog stands. A host that maps and unmaps its surface passes `shown` and
//! `on_hidden`, and the sheet plays its exit before it is gone.

use crate::components::overlays::catcher::Catcher;
use crate::components::overlays::popover::{Stacking, escape_closes, use_float};
use crate::components::overlays::sheet_attach::Attach;
use crate::components::overlays::sheet_width::SheetWidth;
use crate::focus::soon::{focus_element, focus_soon, focus_stop_soon, holds_keyboard};
use crate::host::document::use_document_host;
use crate::host::focused::Focused;
use crate::host::found::Found;
use crate::root::common::Common;
use crate::stack::roving::Edge;
use base_machine::time::{FRAME_SLACK, clock::sleep};
use base_words::Word;
use dioxus::core::queue_effect;
use dioxus::prelude::*;
use std::rc::Rc;
use ui_core::vocab::Dismiss;
use ui_motion::anim::Anim;
use ui_motion::presence::{
    Exit, Presence,
    spec::PresenceSpec,
    use_presence::{Presented, use_presence},
};
use ui_style::tokens::layer::ZLayer;

/// Whether what is behind a sheet still takes the pointer while it is up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SheetModality {
    /// It does: the sheet takes only what lands on it.
    #[default]
    Open,
    /// It does not (see the module doc).
    Modal,
}

/// A sheet.
///
/// `shown` hands its showing to the host (`None`, the default: shown for as long as it is
/// mounted). Mounted shown, it slides in from the top over `--t-big`. Hidden, it slides back up
/// over `--t-move`, leaves the layer stack at once, and `on_hidden` runs once the exit has
/// settled, so the host can unmap its surface then. Shown again while leaving, it is present at
/// once and `on_hidden` does not run. Mounted hidden, it draws nothing until shown.
///
/// `attach` says where it hangs: [`Attach::Window`] (the default) from the top edge,
/// [`Attach::Within`] from the top edge of a pane (a card, a column), centred over it and no wider
/// than it allows, clipped by it as it slides in, [`Attach::Centre`] centred in its root both
/// ways, or [`Attach::Bottom`] standing above the
/// bottom edge (the widget gallery). A centred or bottom sheet needs a root that has a height: an
/// overlay root passes `Ds { extent: RootExtent::Viewport }`.
///
/// `width` is [`SheetWidth::Regular`] (560) by default, [`SheetWidth::Narrow`] (340) for a password prompt, [`SheetWidth::Alert`] (260) for an alert
/// or a password prompt, [`SheetWidth::Wide`] (1040) for a gallery.
///
/// `on_return` is what Return does anywhere in the sheet that no control took for itself: a
/// field's Enter (not a multi-line field's, which adds a line), the sheet's own background. It
/// is the default button's press, so a sheet with a default button passes the same handler to
/// both, and passes `None` while that button is disabled, so Return does nothing then.
/// Escape closes through `onclose`. The first stop of the keyboard is the caller's: a field
/// with `FieldFocus::OnMount`, or a button with `ButtonFocus::OnMount`.
///
/// `common` puts the consumer's `id` (for a host that resolves its blur or input region by id),
/// `data-*` and classes on the panel.
#[component]
pub fn Sheet(
    label: String,
    onclose: EventHandler<()>,
    #[props(default)] shown: Option<bool>,
    #[props(default)] on_hidden: Option<EventHandler<()>>,
    #[props(default)] on_return: Option<EventHandler<()>>,
    #[props(default)] attach: Attach,
    #[props(default)] width: SheetWidth,
    #[props(default)] modality: SheetModality,
    #[props(default)] common: Common,
    children: Element,
) -> Element {
    let float = use_float(ZLayer::Peek, Stacking::Layer(Dismiss::Semitransient));
    let Presented { presence, alias } = use_presence(
        shown.unwrap_or(true),
        PresenceSpec {
            enter: Anim::SheetIn,
            exit: Exit::SheetOut,
        },
        on_hidden,
    );
    // On the stack while up; off it from the moment the exit starts (and while mounted hidden),
    // so Escape reaches whatever is under it.
    let up = matches!(presence, Presence::Entering | Presence::Present);
    let mut joined = use_hook(|| CopyValue::new(true));
    // Before the early return below, so the hooks keep their order while the sheet comes and goes.
    let mut held = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    // A sheet that another surface covered takes the keyboard again once it is on top, unless
    // the keyboard is inside it by then.
    // Its own name in the document, to find an alert's default button in it.
    let instance = use_hook(ui_style::scope::next_instance_id);
    let mut covering = use_hook(|| CopyValue::new(Covering::Unseen));
    use_effect(move || {
        let leads = float.leads();
        let before = *covering.peek();
        let now = before.then(leads);
        covering.set(now);
        let uncovered = before == Covering::Covered && now == Covering::OnTop;
        if let (true, Some(panel)) = (uncovered, held.peek().clone()) {
            take_keyboard(panel, instance);
        }
    });
    if up != *joined.peek() {
        joined.set(up);
        queue_effect(move || {
            if up {
                float.rejoin();
            } else {
                float.withdraw();
            }
        });
    }
    let Some(drawn) = presence.drawn_slug() else {
        float.show(rsx! {}, onclose);
        return rsx! {};
    };
    let class = common.class("ds-sheet");
    let data = common.data_attributes();
    let panel = rsx! {
        div {
            id: common.id.clone(),
            class,
            "data-presence": drawn,
            "data-pulse": alias.slug(),
            "data-attach": attach.slug(),
            "data-width": width.attribute(),
            "data-overscroll": "band",
            "data-sheet": "{instance}",
            role: "dialog",
            "aria-label": "{label}",
            tabindex: "-1",
            onmounted: move |event: MountedEvent| {
                held.set(Some(event.data()));
                take_keyboard(event.data(), instance);
                common.mounted(event);
            },
            onkeydown: move |event| {
                escape_closes(&float, &event, onclose);
                if let Some(press) = on_return
                    && event.key() == Key::Named(NamedKey::Enter)
                {
                    event.stop_propagation();
                    event.prevent_default();
                    press.call(());
                }
            },
            ..data,
            div { class: "ds-sheet-body", {children} }
        }
    };
    let pane = attach.pane().and_then(|anchor| float.within(anchor));
    let stage = attach.stage(panel, pane);
    // A sheet on its way out holds nothing back.
    let catcher = match modality {
        SheetModality::Modal if up => Catcher::Blocking,
        SheetModality::Modal | SheetModality::Open => Catcher::Whole,
    };
    let guarded = if up {
        rsx! {
            {guard(held, Edge::Last, None)}
            {stage}
            {guard(held, Edge::First, None)}
        }
    } else {
        stage
    };
    float.show_around(guarded, onclose, catcher);
    rsx! {}
}

/// A Tab stop on each side of a sheet (and of a popover that may be dismissed): Tab that would
/// leave it lands here and goes round to the far end of the panel (`to`: the leading guard sends
/// Shift+Tab to the last stop, the trailing one Tab to the first), so the keyboard never reaches
/// what is behind.
pub(crate) fn guard(
    panel: CopyValue<Option<Rc<MountedData>>>,
    to: Edge,
    entered: Option<Signal<bool>>,
) -> Element {
    rsx! {
        span {
            class: "ds-sheet-guard",
            tabindex: "0",
            onfocusin: move |_| {
                if let Some(mut entered) = entered {
                    entered.set(true);
                }
                if let Some(panel) = panel.peek().clone() {
                    focus_stop_soon(panel, to);
                }
            },
        }
    }
}

/// Where a sheet has stood on the layer stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Covering {
    /// Not on it yet.
    Unseen,
    /// The topmost layer.
    OnTop,
    /// Under another layer.
    Covered,
}

impl Covering {
    fn then(self, leads: bool) -> Self {
        match (self, leads) {
            (_, true) => Covering::OnTop,
            (Covering::Unseen, false) => Covering::Unseen,
            (Covering::OnTop | Covering::Covered, false) => Covering::Covered,
        }
    }
}

/// The sheet takes the keyboard as it comes up, as a Mac sheet becomes key: the menu or button
/// that opened it may be gone (a context menu's pick), and then no key reached the app. A frame
/// later, so a first stop the caller asked for inside it (a field's or button's `OnMount`, an
/// alert's default button) has had its turn; only if the keyboard is not inside it by then.
/// An alert's keyboard goes to its default button: one that arrives while something else is
/// moving the keyboard (a page closing under it) still has it there, never on the whole sheet.
fn take_keyboard(panel: Rc<MountedData>, instance: u64) {
    let host = use_document_host();
    spawn(async move {
        sleep(FRAME_SLACK).await;
        if holds_keyboard(&panel).await {
            return;
        }
        let default = format!(
            "[*|data-sheet=\"{instance}\"] .ds-alert [*|data-answers=return][*|data-availability=enabled]"
        );
        if let Found::Element(button) = host.geometry().find(&default)
            && focus_element(&button).await == Focused::Done
        {
            return;
        }
        focus_soon(panel);
    });
}
