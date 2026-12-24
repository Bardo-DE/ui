//! Whether a pressed control takes the keyboard: the scope `FocusOnPressScope` that sets it for
//! every control inside.
//!
//! On macOS a control in a formatting bar (an `NSSegmentedControl` that refuses first
//! responder, the Pages and `TextEdit` format bars) acts on a press and leaves the keyboard, the
//! caret and the selection in the text view. A browser button takes the keyboard on the press, and
//! so does Blitz's. [`FocusOnPressScope`] puts `refuses: true` around a bar, and each UI kit control
//! inside (`Button`, `IconButton`, `SegmentedControl`) then prevents its mouse-down's default,
//! which is where the keyboard would move: the text body keeps it, and a later command-I still
//! reaches it. The click still arrives. The scope is a context, not a prop on each control, so one
//! wrapper covers every control in the bar.
//!
//! A finger moves the keyboard when it lifts, not on a mouse-down, so this does not hold for touch.

use dioxus::prelude::*;

/// Whether the controls inside refuse the keyboard (the scope's context).
#[derive(Clone, Copy)]
struct Refuses(bool);

/// Put `refuses` around every control inside: a control that refuses acts on the press and leaves
/// the keyboard where it was; one that does not takes it, as a button does (the default).
#[component]
pub fn FocusOnPressScope(refuses: bool, children: Element) -> Element {
    use_context_provider(|| Refuses(refuses));
    rsx! { {children} }
}

/// Whether the nearest [`FocusOnPressScope`] refuses the keyboard; outside one, no.
fn refuses_focus() -> bool {
    try_consume_context::<Refuses>().is_some_and(|Refuses(refuses)| refuses)
}

/// A control's mouse-down: under a scope that refuses, keep the renderer from moving the keyboard.
pub(crate) fn on_mouse_down(event: &MouseEvent) {
    if refuses_focus() {
        event.prevent_default();
    }
}
