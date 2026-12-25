//! The one-line `input` a `TextField` draws: the input itself, the placeholder over it and, for a
//! secure field, the dots and the caret that replace what the renderer would draw.

use crate::components::fields::text_field_area::area;
use crate::components::fields::text_field_blink::CaretBlink;
use crate::components::fields::text_field_focus::{FieldFocus, FieldFocuser};
use crate::components::fields::text_field_ime::FieldIme;
use crate::components::fields::text_field_mask::{MaskCaret, MaskParts};
use crate::components::fields::text_field_model::{FieldKind, FieldRows};
use crate::components::fields::text_field_secret::takes_text_out;
use crate::focus::targets::Told;
use crate::keys::use_keys;
use base_words::Word;
use dioxus::prelude::*;
use ui_core::text::base::dir_of;
use ui_core::vocab::Availability;
use ui_style::tokens::control_size::ControlSize;

/// Where a field's events go. `onchange` and `onsubmit` take no value: the field already knows it.
#[derive(Clone, Copy)]
pub(crate) struct Handlers {
    pub oninput: EventHandler<String>,
    pub onkey: EventHandler<KeyboardEvent>,
    pub onfocus: EventHandler<()>,
    pub onblur: EventHandler<()>,
    pub onchange: EventHandler<()>,
    /// Enter in a one-line field.
    pub onsubmit: EventHandler<()>,
}

/// Everything the line needs besides its value.
pub(crate) struct Field {
    /// Whether the edge is a bezel (`NSTextField.isBezeled`): a rounded rectangle with a hairline
    /// and the surface ground, the accent ring while it has the caret. Plain (`false`) has no box,
    /// no padding and no ground of its own: font, size, weight, tracking and colour are the
    /// parent's, so a property row's value, a title or a row's name is edited where it reads.
    /// `data-variant`.
    pub bezeled: bool,
    /// How tall a multi-line field is; a line ignores it.
    pub rows: FieldRows,
    pub size: ControlSize,
    pub label: String,
    /// The input's own `id`, from the caller's `Common`.
    pub id: Option<String>,
    pub placeholder: String,
    pub availability: Availability,
    /// `aria-invalid`, while the value is rejected.
    pub invalid: Option<&'static str>,
    /// `aria-description`: why a plain field's value is rejected, which it does not draw.
    pub description: Option<String>,
    pub focus: FieldFocus,
    pub focuser: FieldFocuser,
    /// A masked field's own caret over its dots.
    pub caret: MaskCaret,
    /// The caret's blink: shown again at every key, input and press.
    pub blink: CaretBlink,
    pub handlers: Handlers,
    /// What a host's focus write tells the field, which no renderer event will.
    pub told: Told,
    /// An input method's composition in progress, which hides the placeholder.
    pub ime: FieldIme,
    /// `aria-activedescendant`, for a field whose keys move through a list under it.
    pub active_item: Option<String>,
}

/// The placeholder as a span over the field, shown while the value is empty and no input method
/// is composing (its preedit is not the value yet, but it is drawn): Blitz draws no
/// `placeholder` attribute and has no `::placeholder` (O-23's fallback). The input carries the
/// text as `aria-placeholder` instead, so a browser does not draw it twice.
pub(crate) fn placeholder_shown(value: &str, placeholder: &str, composing: bool) -> Option<String> {
    (value.is_empty() && !placeholder.is_empty() && !composing).then(|| placeholder.to_string())
}

/// `aria-placeholder`, when there is a placeholder at all.
pub(crate) fn aria_placeholder(placeholder: &str) -> Option<String> {
    (!placeholder.is_empty()).then(|| placeholder.to_string())
}

/// The field's text as it draws: a line (text, a search or a secret; a secure field writes no
/// `value`) or, for a multi-line field, a `textarea`.
#[expect(
    clippy::too_many_lines,
    reason = "one `rsx!` tree whose handlers are written where they apply"
)]
pub(crate) fn line(field: Field, kind: FieldKind, value: String) -> Element {
    let keys = use_keys();
    if kind == FieldKind::Multiline {
        return area(field, &value);
    }
    let Field {
        bezeled,
        size,
        label,
        id,
        placeholder,
        availability,
        invalid,
        description,
        focus,
        focuser,
        caret,
        handlers,
        told,
        ime,
        blink,
        active_item,
        ..
    } = field;
    let count = kind.mask(&value).map_or(0, |dots| dots.chars().count());
    let owner = caret.owner(count);
    let mask = (count > 0).then(|| MaskParts::cut(count, caret.selection(), owner));
    let shown = placeholder_shown(&value, &placeholder, ime.composing());
    // A secure field writes no text, whoever holds it (a caller that empties its text remounts
    // the line, see `TextField`).
    let written = match kind {
        FieldKind::Secure => None,
        FieldKind::Plain | FieldKind::Search | FieldKind::Multiline => Some(value),
    };
    let secret = kind == FieldKind::Secure;
    rsx! {
        span {
            class: "ds-input-wrap",
            "data-variant": if bezeled { "bezeled" } else { "plain" },
            "data-size": size.slug(),
            "data-blink": blink.attr(),
            input {
                id,
                class: "ds-input",
                "data-variant": if bezeled { "bezeled" } else { "plain" },
                r#type: kind.input_type(),
                "data-kind": kind.data_kind(),
                "data-caret": owner.data_caret(),
                "aria-label": "{label}",
                "aria-placeholder": aria_placeholder(&placeholder),
                "aria-invalid": invalid,
                "aria-description": description,
                "aria-disabled": availability.aria_disabled(),
                "aria-busy": availability.aria_busy(),
                "aria-activedescendant": active_item,
                autocomplete: "off",
                value: written,
                onmounted: move |event| {
                    caret.mounted(&event);
                    ime.mounted(&event);
                    focuser.mounted(focus, &event, told);
                },
                onfocus: move |_| {
                    caret.refresh();
                    handlers.onfocus.call(());
                },
                onblur: move |_| {
                    caret.refresh();
                    ime.left();
                    handlers.onchange.call(());
                    handlers.onblur.call(());
                },
                onmousedown: move |_| {
                    caret.refresh();
                    blink.restart();
                },
                onmouseup: move |_| caret.refresh(),
                oninput: move |event| {
                    caret.refresh();
                    blink.restart();
                    if availability == Availability::Enabled {
                        handlers.oninput.call(one_line(event.value()));
                    }
                },
                oncopy: move |event| {
                    if secret {
                        event.prevent_default();
                    }
                },
                oncut: move |event| {
                    if secret {
                        event.prevent_default();
                    }
                },
                onkeydown: move |event: KeyboardEvent| {
                    caret.refresh();
                    blink.restart();
                    if secret
                        && keys.with_keymap(|keymap| {
                            takes_text_out(keymap, &event.key(), event.modifiers())
                        })
                    {
                        event.prevent_default();
                    }
                    // The keys an input method is composing with are its own: Return takes a
                    // candidate and Escape leaves it, and neither submits, commits or closes.
                    if event.is_composing() {
                        event.stop_propagation();
                        return;
                    }
                    if event.key() == Key::Named(NamedKey::Enter) {
                        handlers.onchange.call(());
                        if availability == Availability::Enabled {
                            handlers.onsubmit.call(());
                        }
                    }
                    handlers.onkey.call(event);
                },
                onkeyup: move |_| caret.refresh(),
            }
            if let Some(parts) = mask {
                span { class: "ds-input-mask", "aria-hidden": "true",
                    "{parts.before}"
                    if !parts.selected.is_empty() {
                        span { class: "ds-input-mask-selected", "{parts.selected}" }
                    }
                    if parts.caret {
                        span { class: "ds-input-caret" }
                    }
                    "{parts.after}"
                }
            }
            if let Some(text) = shown {
                span { class: "ds-input-placeholder ds-truncate", "aria-hidden": "true", dir: dir_of(&text), "{text}" }
            }
        }
    }
}

/// `typed` as one line, for a paste of several into a single-line input: the lines joined by a
/// space, the empty ones dropped. An application that reads the lines itself takes the paste
/// (`onpaste` around the field, preventing its default).
fn one_line(typed: String) -> String {
    if !typed.contains(['\r', '\n']) {
        return typed;
    }
    typed
        .split(['\r', '\n'])
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::{aria_placeholder, one_line, placeholder_shown};

    #[test]
    fn pasted_lines_become_one() {
        assert_eq!(
            one_line("a@x.test\r\nb@x.test\n".to_string()),
            "a@x.test b@x.test"
        );
        assert_eq!(one_line(" as typed ".to_string()), " as typed ");
    }

    #[test]
    fn the_placeholder_shows_only_over_an_empty_value_with_nothing_composing() {
        const CASES: &[(&str, &str, bool, Option<&str>)] = &[
            ("", "Add a person", false, Some("Add a person")),
            ("Dana", "Add a person", false, None),
            ("", "", false, None),
            // Pinyin being composed: drawn in the field, not yet its value.
            ("", "Add a person", true, None),
        ];
        for &(value, placeholder, composing, want) in CASES {
            assert_eq!(
                placeholder_shown(value, placeholder, composing).as_deref(),
                want
            );
        }
        assert_eq!(aria_placeholder("").as_deref(), None);
        assert_eq!(aria_placeholder("x").as_deref(), Some("x"));
    }
}
