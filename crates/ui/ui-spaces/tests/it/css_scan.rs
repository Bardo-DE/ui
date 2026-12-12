//! Scans of the Spaces sheets: which classes they style, and that they use tokens only. The same two
//! scans as `ui-components`'s `controls/css_scan.rs`, which this crate's tests cannot name.

/// Every value of every `class="..."` attribute in `html`.
pub fn classes(html: &str) -> Vec<&str> {
    html.split("class=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .flat_map(str::split_whitespace)
        .collect()
}

/// Whether `css` has a `.class` selector for exactly this class, not one it prefixes.
pub fn styles_class(css: &str, class: &str) -> bool {
    let needle = format!(".{class}");
    css.match_indices(&needle).any(|(at, _)| {
        !css[at + needle.len()..]
            .starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    })
}

/// `css` with its comments removed.
fn without_comments(css: &str) -> String {
    let mut out = String::new();
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        rest = rest[start..]
            .find("*/")
            .map_or("", |end| &rest[start + end + 2..]);
    }
    out.push_str(rest);
    out
}

/// What a control stylesheet may not contain (the coherence rules, ARCHITECTURE.md "Repo rules";
/// spike S2, S12).
pub fn token_violations(css: &str) -> Vec<String> {
    let css = without_comments(css);
    let mut found = Vec::new();
    for banned in [
        "rgb(",
        "rgba(",
        "hsl(",
        "cubic-bezier",
        ":focus-visible",
        ":focus-within",
        "!important",
        "@keyframes",
        ":root",
        "text-overflow",
        "color-mix",
    ] {
        if css.contains(banned) {
            found.push(format!("contains {banned}"));
        }
    }
    // The `filter` and `backdrop-filter` properties, not a class that names a filter
    // (`.ds-menu-filter`).
    if css
        .match_indices("filter")
        .any(|(at, word)| css[at + word.len()..].trim_start().starts_with(':'))
    {
        found.push("contains a filter property".to_string());
    }
    for (at, _) in css.match_indices('#') {
        found.push(format!(
            "a # at {at}: {}",
            &css[at..(at + 8).min(css.len())]
        ));
    }
    for (at, _) in css.match_indices('[') {
        if !css[at + 1..].starts_with("*|") {
            found.push(format!(
                "attribute selector without *|: {}",
                &css[at..(at + 24).min(css.len())]
            ));
        }
    }
    for (at, _) in css.match_indices("font-family:") {
        let value = css[at + "font-family:".len()..].trim_start();
        if !(value.starts_with("var(--") || value.starts_with("inherit")) {
            found.push(format!(
                "literal font-family: {}",
                &value[..value.len().min(24)]
            ));
        }
    }
    for word in css.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.')) {
        let number = word.strip_suffix("ms").or_else(|| word.strip_suffix('s'));
        if number
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit() || c == '.'))
        {
            found.push(format!("literal duration {word}"));
        }
    }
    found
}
