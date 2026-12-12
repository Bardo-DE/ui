//! The Spaces sheets use tokens only: no colour, duration, font or unprefixed attribute selector
//! written by hand (the scan the kit's own component sheets pass, `css_scan::token_violations`).

use crate::css_scan::token_violations;

/// The sheets (by `ui_spaces::component_sheets()` name) scanned.
const SHEETS: &[&str] = &["space_editor"];

#[test]
fn the_spaces_sheets_use_tokens_only() {
    let all = ui_spaces::component_sheets();
    let mut failures = Vec::new();
    for name in SHEETS {
        let Some((_, css)) = all.iter().find(|(n, _)| n == name) else {
            failures.push(format!("{name}: not in the component list"));
            continue;
        };
        for problem in token_violations(css) {
            failures.push(format!("{name}.css: {problem}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
