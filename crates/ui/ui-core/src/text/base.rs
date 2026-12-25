//! Which way a line of text reads, from its own first strong character, as `dir="auto"` does.
//!
//! An element with `.ds-truncate` takes its base direction from its text already; its end fade
//! is at the left only when the element also says `dir="rtl"`, which [`dir_of`] answers.

/// `Some("rtl")` for text whose first letter is Hebrew, Arabic or another right-to-left script's;
/// `None` otherwise. Digits and punctuation say nothing.
#[must_use]
pub fn dir_of(text: &str) -> Option<&'static str> {
    let first = text.chars().find(|letter| letter.is_alphabetic())?;
    right_to_left(first).then_some("rtl")
}

/// Whether `letter` is in one of the right-to-left blocks.
fn right_to_left(letter: char) -> bool {
    matches!(
        letter,
        '\u{0590}'..='\u{08FF}'
            | '\u{FB1D}'..='\u{FDFF}'
            | '\u{FE70}'..='\u{FEFF}'
            | '\u{10800}'..='\u{10FFF}'
            | '\u{1E800}'..='\u{1EFFF}'
    )
}

#[cfg(test)]
mod tests {
    use super::dir_of;

    #[test]
    fn the_first_letter_says_which_way_the_line_reads() {
        assert_eq!(dir_of("12: שלום"), Some("rtl"));
        assert_eq!(dir_of("مرحبا re: x"), Some("rtl"));
        assert_eq!(dir_of("Re: שלום"), None);
        assert_eq!(dir_of("12 — 13"), None);
    }
}
