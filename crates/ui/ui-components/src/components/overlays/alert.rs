//! Alert: a short question or notice with one to three or more buttons, as the Mac draws an
//! `NSAlert` before Liquid Glass (design/30 section 2.5, design/04-COMPONENTS.md section 55): a
//! narrow panel, everything centred in one column (an optional hero icon at 64, a bold title, the
//! message in the soft ink), then the buttons. It stands in a [`Sheet`] and dims nothing.
//!
//! Buttons (`AlertButton`): the first is the default unless it is destructive, when the first
//! that is not is (`default_button`); one that cancels answers Escape. One or two lie side by side
//! at equal width with the default on the right, three or more stack with the default on top
//! (`FooterLayout`).
//!
//! Keys (design/06-INTERACTIONS.md sections 17 and 18): Escape presses the Cancel button, unless
//! the caller asked to hear a dismissal (`on_dismiss`), when Escape reports that instead and
//! presses nothing, so "dismissed" and "Don't Allow" are different answers; Return
//! presses the button that has the keyboard, or the default button when none has; Space presses
//! the button that has it; Tab and Shift+Tab move between the buttons, wrapping, since the alert is modal. The
//! keyboard starts on the default button. Blitz synthesises no click from a key, and each key
//! taken here is prevented, so a browser's synthesised click cannot press a button twice.
//!
//! Where it stands: `Flow::Floating` (the default) is a modal `Sheet` in the overlay, centred in
//! the whole root (a full window): nothing behind it takes a press, wheel or key until it is
//! answered, and a second alert stands over the first, which answers again once the second is gone.
//! `Flow::Inline` draws the same panel where the caller renders it,
//! covering the nearest positioned ancestor (a control-center popover) and catching the pointer
//! for the popover under it, with no layer of its own on the stack.
//!
//! Arming (`arm_after`): an alert may hold its answers off for a moment after it appears, so a
//! keypress or click already in flight (the person typing in the window under a permission
//! question) cannot answer it. Until it arms the buttons are disabled and Return, Escape, Space
//! and clicks do nothing, Escape included: it dismisses nothing and reports nothing. The wait is
//! an `Arming` machine on the UI kit's clock; it starts when the alert mounts. Unset, an alert is
//! armed at once and nothing here is drawn or done.
//!
//! An alert may carry a suppression `Checkbox` under its message ("Do not show this again") and a
//! help button (the `Help` bezel) at the foot's leading corner.
//!
//! Its children are a content slot: whatever the caller puts in the `Alert { ... }` block is drawn
//! centred in the column between the message and the buttons (an account pop-up, an install
//! command, a spinner), so a question that needs more than words still has the alert's keys and
//! buttons. An alert with no buttons (one that waits on a spinner) draws no footer, answers Return
//! with nothing, and answers Escape only when the caller listens for a dismissal and the keyboard
//! is inside the column.
//!
//! [`AlertColumn`] is the same column bare, for a host that puts it in a window of its own rather
//! than a sheet: it takes the alert's words, buttons, keys and slot, and brings no sheet, no
//! stage and no entrance. Escape and Return act while the keyboard is inside it.

use crate::components::content::icon_source::IconSource;
use crate::components::content::icon_view::IconView;
use crate::components::content::text_runs::{TextLine, text};
use crate::components::controls::button::Button;
use crate::components::controls::button_model::{Answers, Bezel};
use crate::components::controls::checkbox::Checkbox;
use crate::components::overlays::alert_arming::{AlertInput, Arming};
use crate::components::overlays::alert_model::{
    AlertButton, AlertRole, AlertStyle, FooterLayout, Suppression, default_button, tab_target,
};
use crate::components::overlays::alert_words::Words;
use crate::components::overlays::flow::Flow;
use crate::components::overlays::sheet::{Sheet, SheetModality};
use crate::components::overlays::sheet_attach::Attach;
use crate::components::overlays::sheet_width::SheetWidth;
use crate::focus::soon::focus_soon;
use crate::root::common::Common;
use base_words::Word;
use dioxus::prelude::*;
use std::rc::Rc;
use std::time::Duration;
use ui_core::vocab::Availability;
use ui_motion::anim::Anim;
use ui_motion::machine::use_machine;
use ui_motion::presence::{
    Exit,
    spec::PresenceSpec,
    use_presence::{Presented, use_presence},
};
use ui_style::icon::Icon;
use ui_style::icon::render::{IconPx, IconSize};
use ui_style::tokens::control_size::ControlSize;

/// The hero icon's side (design/34 section 3.7).
const HERO_PX: u8 = 64;
/// The Critical badge's side, at the hero's lower right.
const BADGE_PX: u8 = 20;

/// A question or notice with buttons.
///
/// `title` is the question ("Turn Bluetooth off?"), `message` what follows from it; `buttons` are
/// its answers (see the module doc for their order and roles); `style` is `data-style`; `icon` is
/// drawn at 64 above the title, the caller's (an app's or provider's icon; none by default, and
/// then nothing is reserved for it); a `Critical` alert badges it with a warning glyph.
///
/// `flow: Flow::Inline` draws it where the caller renders it, over the nearest positioned
/// ancestor, for a surface too small for a sheet's root (a 320 px control-center popover);
/// render it last in that container. `Flow::Floating` (the default) centres it in the root's
/// overlay, which needs a root with a height (`RootExtent::Viewport`). `shown` and `on_hidden`
/// are the sheet's, for a host that hides it with its exit rather than unmounting it.
///
/// `on_dismiss` is how the alert hears that it was dismissed rather than answered: Escape, or the
/// sheet closing by any other way than a button. While it is set, that is reported there and no
/// button is pressed (not even Cancel), so a caller can tell "dismissed" from the person pressing
/// "Don't Allow". Unset, a dismissal presses the Cancel button, as before.
///
/// `arm_after` holds the answers off for that long after the alert appears (see the module doc):
/// its buttons are disabled and every key and click is ignored until then, so an answer already
/// in flight cannot land on a question the person has not seen. Read when the alert mounts.
/// `None` (the default) arms it at once.
///
/// The children are the content slot (see the module doc), drawn between the message and the
/// buttons. `announce` marks the message `role="alert"`, so a screen reader speaks it as the
/// alert appears (a failure's reason); off by default.
///
/// `common` goes on the panel (the sheet), so a host whose blur region resolves an id finds it.
#[component]
pub fn Alert(
    #[props(into)] title: String,
    #[props(default)] message: Option<TextLine>,
    buttons: Vec<AlertButton>,
    #[props(default)] style: AlertStyle,
    #[props(default)] icon: Option<IconSource>,
    #[props(default)] suppression: Option<Suppression>,
    #[props(default)] help: Option<EventHandler<()>>,
    #[props(default)] on_dismiss: Option<EventHandler<()>>,
    #[props(default)] arm_after: Option<Duration>,
    #[props(default)] announce: bool,
    #[props(default)] flow: Flow,
    #[props(default)] shown: Option<bool>,
    #[props(default)] on_hidden: Option<EventHandler<()>>,
    #[props(default)] common: Common,
    children: Element,
) -> Element {
    let words = use_words(Say {
        title: title.clone(),
        message,
        style,
        buttons,
        icon,
        suppression,
        help,
        dismiss: on_dismiss,
        arm_after,
        announce,
    });
    match flow {
        Flow::Floating => {
            let escape = words.clone();
            let enter = words.clone();
            rsx! {
                Sheet {
                    label: title,
                    onclose: move |()| escape.answer(AlertInput::Escape),
                    // Return with the keyboard on the panel itself, outside the column.
                    on_return: move |()| enter.answer(AlertInput::Return),
                    modality: SheetModality::Modal,
                    shown,
                    on_hidden,
                    attach: Attach::Centre,
                    width: SheetWidth::Alert,
                    common,
                    AlertBody { words, {children} }
                }
            }
        }
        Flow::Inline => rsx! {
            InlineAlert { words, shown, on_hidden, common, {children} }
        },
    }
}

/// The alert drawn in place: a stage over the nearest positioned ancestor holding the sheet's
/// panel, centred, with the sheet's entrance and exit.
#[component]
fn InlineAlert(
    words: Words,
    shown: Option<bool>,
    on_hidden: Option<EventHandler<()>>,
    common: Common,
    children: Element,
) -> Element {
    let Presented { presence, alias } = use_presence(
        shown.unwrap_or(true),
        PresenceSpec {
            enter: Anim::SheetIn,
            exit: Exit::SheetOut,
        },
        on_hidden,
    );
    let Some(drawn) = presence.drawn_slug() else {
        return rsx! {};
    };
    let class = common.class("ds-sheet");
    let data = common.data_attributes();
    rsx! {
        div { class: "ds-alert-stage", "data-flow": Flow::Inline.attr(),
            div { class: "ds-sheet-stage",
                div {
                    id: common.id.clone(),
                    class,
                    "data-presence": drawn,
                    "data-pulse": alias.slug(),
                    "data-attach": Attach::Centre.slug(),
                    "data-width": SheetWidth::Alert.attribute(),
                    role: "alertdialog",
                    "aria-label": "{words.title}",
                    onmounted: move |event| common.mounted(event),
                    ..data,
                    AlertBody { words: words.clone(), {children} }
                }
            }
        }
    }
}

/// The alert's column without a sheet: the same words, buttons and keys as [`Alert`] (its
/// props of those names, `announce` included, mean the same here), for a host that draws it in a window of its own. The
/// children are the content slot between the message and the buttons. Return presses the default
/// button and Escape the Cancel button, or reports `on_dismiss` when it is set, while the keyboard
/// is inside the column; the keyboard starts on the default button.
#[component]
pub fn AlertColumn(
    #[props(into)] title: String,
    #[props(default)] message: Option<TextLine>,
    buttons: Vec<AlertButton>,
    #[props(default)] style: AlertStyle,
    #[props(default)] icon: Option<IconSource>,
    #[props(default)] suppression: Option<Suppression>,
    #[props(default)] help: Option<EventHandler<()>>,
    #[props(default)] on_dismiss: Option<EventHandler<()>>,
    #[props(default)] arm_after: Option<Duration>,
    #[props(default)] announce: bool,
    children: Element,
) -> Element {
    let words = use_words(Say {
        title,
        message,
        style,
        buttons,
        icon,
        suppression,
        help,
        dismiss: on_dismiss,
        arm_after,
        announce,
    });
    rsx! {
        AlertBody { words, {children} }
    }
}

/// What a caller says to an alert, before it has an arming machine.
struct Say {
    title: String,
    message: Option<TextLine>,
    style: AlertStyle,
    buttons: Vec<AlertButton>,
    icon: Option<IconSource>,
    suppression: Option<Suppression>,
    help: Option<EventHandler<()>>,
    dismiss: Option<EventHandler<()>>,
    arm_after: Option<Duration>,
    announce: bool,
}

/// The words with the arming machine that holds the answers off, started as the alert mounts.
fn use_words(say: Say) -> Words {
    let Say {
        title,
        message,
        style,
        buttons,
        icon,
        suppression,
        help,
        dismiss,
        arm_after,
        announce,
    } = say;
    let arming = use_machine(
        move |at| Arming::after(at, arm_after),
        (),
        || (),
        |(), _| {},
    );
    Words {
        title,
        message,
        style,
        buttons,
        icon,
        suppression,
        help,
        dismiss,
        arming,
        announce,
    }
}

/// The column: icon, title, message, the caller's slot, and the buttons, with the keys.
#[component]
fn AlertBody(words: Words, children: Element) -> Element {
    let roles = words.roles();
    let default = default_button(&roles);
    let count = words.buttons.len();
    let elements = use_hook(|| CopyValue::new(Vec::<Option<Rc<MountedData>>>::new()));
    let answer = {
        let words = words.clone();
        EventHandler::new(move |input: AlertInput| words.answer(input))
    };
    let arming = words.arming;
    let availability = arming.state().read().availability();
    // An alert that waits has its default button disabled, which cannot hold the keyboard: when
    // it arms, the keyboard goes there, as it would have at mount.
    let started = use_hook(|| *arming.state().peek());
    use_effect(move || {
        let now = *arming.state().read();
        let target = default.and_then(|index| elements.peek().get(index).cloned().flatten());
        if let (Arming::Armed, Arming::Waiting { .. }, Some(target)) = (now, started, target) {
            focus_soon(target);
        }
    });
    rsx! {
        div {
            class: "ds-alert",
            "data-style": words.style.slug(),
            onkeydown: move |event| match event.key() {
                Key::Named(NamedKey::Escape) => {
                    event.stop_propagation();
                    event.prevent_default();
                    answer.call(AlertInput::Escape);
                }
                Key::Named(NamedKey::Enter) => {
                    event.stop_propagation();
                    event.prevent_default();
                    // A held key answers once.
                    if !event.is_auto_repeating() {
                        answer.call(AlertInput::Return);
                    }
                }
                _ => {}
            },
            if let Some(icon) = words.icon {
                div { class: "ds-alert-icon",
                    IconView { source: icon, size: IconSize::Px(IconPx(HERO_PX)) }
                    if words.style == AlertStyle::Critical {
                        span { class: "ds-alert-badge",
                            IconView { source: IconSource::Glyph(Icon::TriangleAlert), size: IconSize::Px(IconPx(BADGE_PX)) }
                        }
                    }
                }
            }
            div { class: "ds-alert-title", "{words.title}" }
            if let Some(message) = &words.message {
                div { class: "ds-alert-body", role: words.announce.then_some("alert"), {text(message)} }
            }
            {children}
            if let Some(suppression) = words.suppression.clone() {
                div { class: "ds-alert-suppression",
                    Checkbox {
                        label: suppression.label,
                        value: suppression.value,
                        size: ControlSize::Small,
                        onchange: suppression.onchange,
                    }
                }
            }
            if let Some(help) = words.help {
                div { class: "ds-alert-help",
                    Button { bezel: Bezel::Help, label: "Help", onclick: move |_| help.call(()) }
                }
            }
            if count > 0 {
                div { class: "ds-alert-footer", "data-layout": FooterLayout::of(count).slug(),
                    for (index , button) in words.buttons.iter().enumerate() {
                        {slot(&Slot { index, count, button, default, availability, answer, elements })}
                    }
                }
            }
        }
    }
}

/// What one slot draws.
struct Slot<'a> {
    index: usize,
    count: usize,
    button: &'a AlertButton,
    default: Option<usize>,
    availability: Availability,
    answer: EventHandler<AlertInput>,
    elements: CopyValue<Vec<Option<Rc<MountedData>>>>,
}

/// One button in its slot: the slot takes Space for the button inside it and Tab to the next
/// button, and the default button takes the keyboard as it mounts.
fn slot(slot: &Slot<'_>) -> Element {
    let Slot {
        index,
        count,
        button,
        default,
        availability,
        answer,
        mut elements,
    } = *slot;
    let is_default = default == Some(index);
    let (answers, destructive) = face(button.role, is_default);
    rsx! {
        span {
            key: "{index}",
            class: "ds-alert-slot",
            onkeydown: move |event| {
                let key = event.key();
                if is_space(&key) {
                    event.stop_propagation();
                    event.prevent_default();
                    answer.call(AlertInput::Press(index));
                } else if key == Key::Named(NamedKey::Tab) {
                    event.stop_propagation();
                    event.prevent_default();
                    let target = tab_target(count, index, event.modifiers().shift());
                    if let Some(Some(next)) = elements.peek().get(target).cloned() {
                        focus_soon(next);
                    }
                }
            },
            Button {
                common: Common { mounted: Some(EventHandler::new(move |event: MountedEvent| {
                    let mut kept = elements.write();
                    if kept.len() <= index {
                        kept.resize(index + 1, None);
                    }
                    kept[index] = Some(event.data());
                    if is_default {
                        focus_soon(event.data());
                    }
                })), ..button.common.clone() },
                answers,
                destructive,
                size: ControlSize::Regular,
                availability,
                label: button.label.clone(),
                onclick: move |_| answer.call(AlertInput::Press(index)),
            }
        }
    }
}

/// How a button is drawn: the default answers Return and takes the accent, a Cancel that is not
/// the default answers Escape, a destructive action that is not the default is a destructive
/// button (the alert's stylesheet fills it with `--danger` and `--danger-ink`).
fn face(role: AlertRole, is_default: bool) -> (Answers, bool) {
    match (role, is_default) {
        (_, true) => (Answers::Return, false),
        (AlertRole::Destructive, false) => (Answers::Nothing, true),
        (AlertRole::Cancel, false) => (Answers::Escape, false),
        (AlertRole::Normal, false) => (Answers::Nothing, false),
    }
}

/// Whether a key is Space.
fn is_space(key: &Key) -> bool {
    *key == Key::Character(" ".into())
}

#[cfg(test)]
mod tests {
    use super::{face, is_space};
    use crate::components::controls::button_model::Answers;
    use crate::components::overlays::alert_model::AlertRole::{Cancel, Destructive, Normal};
    use dioxus::prelude::Key;

    #[test]
    fn space_is_the_space_character() {
        assert!(is_space(&Key::Character(" ".into())));
        assert!(!is_space(&Key::Character("a".into())));
    }

    #[test]
    fn the_default_answers_return_and_a_destructive_action_is_red() {
        let cases = [
            (Cancel, false, (Answers::Escape, false)),
            (Normal, true, (Answers::Return, false)),
            (Normal, false, (Answers::Nothing, false)),
            (Cancel, true, (Answers::Return, false)),
            (Destructive, false, (Answers::Nothing, true)),
        ];
        for (role, is_default, want) in cases {
            assert_eq!(face(role, is_default), want, "{role:?} {is_default}");
        }
    }
}
