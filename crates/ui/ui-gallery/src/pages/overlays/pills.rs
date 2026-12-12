//! The overlays page's second half: hover cards and tooltips, and the toast.

use crate::pages::Section;
use dioxus::prelude::*;
use ui_components::components::content::avatar::{AvatarSize, AvatarTone};
use ui_components::components::controls::button_model::{Bezel, ImagePosition};
use ui_components::components::controls::key_equivalent::{KeyEquivalent, KeyStyle};
use ui_components::components::overlays::hover_card::target::{HoverTarget, TargetElement};
use ui_components::prelude::*;
use ui_components::stack::hover_hub::{HoverKey, HoverKind, use_hover_hub};
use ui_components::stack::toast_hub::{ToastAction, UndoToken, use_toast_hub};
use ui_components::style::icon::render::Glyph;
use ui_components::style::tokens::control_size::ControlSize;

/// The hover targets, one per card kind.
const TARGETS: [(HoverKind, &str, &str); 4] = [
    (
        HoverKind::Thread,
        "thread:88",
        "Re: UIDL stability (thread card)",
    ),
    (HoverKind::Sender, "sender:3", "Dana Okafor (sender card)"),
    (
        HoverKind::Account,
        "account:1",
        "Work account (account card)",
    ),
    (HoverKind::Side, "side:2", "Pinned: Mei Chen (side card)"),
];

/// The kind of card `key`'s target opens: the target table's, or a pinned person's side card.
/// A tooltip's key is not in either, and draws its own surface.
fn card_kind(key: &HoverKey) -> Option<HoverKind> {
    let id = key.0.as_str();
    TARGETS
        .iter()
        .find(|(_, target, _)| *target == id)
        .map(|(kind, _, _)| *kind)
        .or_else(|| {
            PINNED
                .iter()
                .any(|(pinned, _)| *pinned == id)
                .then_some(HoverKind::Side)
        })
}

/// Pinned people drawn as list items that are hover targets themselves.
const PINNED: [(&str, &str); 2] = [("side:4", "Sam Lindqvist"), ("side:5", "Priya Raman")];

/// Hover targets for every card kind, and the tooltip.
#[component]
pub fn Cards() -> Element {
    let hub = use_hover_hub();
    // A hook-keyed card is drawn by its own section (`overlays::hover_card_hooks`).
    let open = hub.open().or_else(|| hub.leaving()).filter(|(key, _)| {
        !key.0
            .starts_with(crate::pages::overlays::hover_card_hooks::HOOK_KEYED)
    });
    rsx! {
        Section {
            title: "Hover cards and tooltips",
            note: "Rest the pointer on a target: 500 ms to open a card, 150 ms to close, then warm for 400 ms so the next opens at once; a tooltip opens at once (an app can ask for a 1 s wait). The pinned people below are li targets (TargetElement::Li). A control's title is a tooltip too: hover the two toolbar icons (each shows at once; a press hides it); inside a Tooltip a control shows only that one.",
            div { class: "g-row",
                for (kind , key , text) in TARGETS {
                    HoverTarget { hover_key: HoverKey(key.to_string()), kind,
                        Button { bezel: Bezel::Inline, label: text, onclick: |_| {} }
                    }
                }
            }
            ul { class: "g-list g-stage-pad",
                for (key , name) in PINNED {
                    HoverTarget { key: "{key}", hover_key: HoverKey(key.to_string()), kind: HoverKind::Side, as_: TargetElement::Li,
                        Button { bezel: Bezel::Inline, label: format!("Pinned: {name} (li target)"), onclick: |_| {} }
                    }
                }
            }
            div { class: "g-row",
                Button { bezel: Bezel::Toolbar, image: ImagePosition::Only, icon: Some(IconSource::from(Icon::Archive)), label: "Archive", title: Some("Archive".to_owned()), title_shortcut: Some(Shortcut(vec![ShortcutKey::Super, ShortcutKey::Char('e')])), onclick: |_| {} }
                Button { bezel: Bezel::Toolbar, image: ImagePosition::Only, icon: Some(IconSource::from(Icon::Reply)), label: "Reply", title: Some("Reply".to_owned()), title_shortcut: Some(Shortcut(vec![ShortcutKey::Super, ShortcutKey::Char('r')])), onclick: |_| {} }
            }
            div { class: "g-row",
                Tooltip { text: "Archive", shortcut: Some(Shortcut(vec![ShortcutKey::Super, ShortcutKey::Char('e')])),
                    Button { size: ControlSize::Mini, label: "Tooltip", onclick: |_| {} }
                }
                Tooltip { text: "Snooze",
                    Button { size: ControlSize::Mini, label: "Another tooltip", onclick: |_| {} }
                }
            }
            if let Some((key, kind)) = open.and_then(|(key, _)| card_kind(&key).map(|kind| (key, kind))) {
                HoverCard { key: "{key.0}", kind,
                    div { class: "ds-hovercard-person",
                        Avatar { initial: 'D', size: AvatarSize::Size34, tone: AvatarTone::Ink }
                        div {
                            h5 { class: "ds-hovercard-title", "Dana Okafor" }
                            div { class: "ds-hovercard-sub", "{key.0}" }
                        }
                    }
                    div { class: "ds-hovercard-stats",
                        span { b { "14" } "threads" }
                        span { b { "Mon" } "last wrote" }
                    }
                    div { class: "ds-hovercard-flag", "data-tone": "danger",
                        Glyph { icon: Icon::OctagonAlert, size: IconSize::Compact }
                        span { "Not the address Dana usually writes from." }
                    }
                    div { class: "ds-hovercard-foot",
                        "stays unread while you look"
                        span { class: "ds-hovercard-keys",
                            KeyEquivalent { shortcut: Shortcut(vec![ShortcutKey::Space]) , style: KeyStyle::Cap}
                            " peek"
                        }
                    }
                }
            }
        }
    }
}

/// The toast.
#[component]
pub fn Pills() -> Element {
    let toasts = use_toast_hub();
    let mut next = use_signal(|| 10u64);
    rsx! {
        Section { title: "Toast", note: "The toast slides in from the right edge, holds for 5 s (the pointer over it pauses the hold) and slides out; swipe it to the right to dismiss it, or press Undo, or the consumer's own button (ToastHub::push_action, here View).",
            div { class: "g-row",
                Button {
                    label: "Push a toast with undo",
                    onclick: move |_| {
                        toasts.push("Archived “Lunch on Thursday?”".to_string(), Some(UndoToken(next())));
                        next += 1;
                    },
                }
                Button { label: "Push one without", onclick: move |_| toasts.push("Saved".to_string(), None) }
                Button {
                    label: "Push one with View",
                    onclick: move |_| toasts.push_action(
                        "Sent to Travel".to_string(),
                        ToastAction::new("View").with_icon(Icon::ArrowRight),
                        EventHandler::new(|()| {}),
                    ),
                }
                span { class: "g-code", "last undo: {toasts.last_undo().map_or(\"none\".to_string(), |token| token.0.to_string())}" }
            }
        }
    }
}
