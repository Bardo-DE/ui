//! Where the keyboard goes when the element that had it leaves the document.

/// Where the keyboard goes when the element that had it leaves the document.
///
/// For a window or a harness. (A press on something not focusable is Blitz's to answer: the nearest focusable
/// ancestor takes the keyboard, under either value.)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FocusFallback {
    /// To the nearest focusable ancestor it had (a `tabindex`, or a natively focusable
    /// element); nowhere if there is none.
    #[default]
    Ancestor,
    /// Blitz's own: the focus is left nowhere.
    BlitzDefault,
}
