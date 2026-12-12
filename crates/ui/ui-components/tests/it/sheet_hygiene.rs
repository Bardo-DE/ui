//! The component sheets use tokens only: no colour, duration, font or unprefixed attribute
//! selector written by hand. One scan over the sheets the component suites used to scan each for
//! its own (controls, lists, forms, overlays); a new sheet is a name in the
//! table, not a new test.

use crate::css_scan::{STYLES, token_violations};

/// The sheets (by `ui_components::component_sheets()` name) scanned besides the controls' own.
const SHEETS: &[&str] = &[
    "form",
    "form_section",
    "icon_tile",
    "pane_stack",
    "row",
    "list",
    "disclosure",
    "command_pill",
    "command_line",
    "provider_mark",
    "drag_ghost",
    "edge_peek",
    "text_runs",
    "command_palette",
    "hover_card",
    "menu",
    "menu_item",
    "peek",
    "popover",
    "scrim",
    "sheet",
    "toast",
    "tooltip",
];

#[test]
fn component_sheets_use_tokens_only() {
    let all = ui_components::component_sheets();
    let mut failures = Vec::new();
    for name in SHEETS {
        let Some((_, css)) = all.iter().find(|(n, _)| n == name) else {
            failures.push(format!("{name}: not in the component list"));
            continue;
        };
        if css.trim().starts_with("/*") && css.lines().count() < 3 {
            failures.push(format!("{name}.css is still the stub"));
        }
        for problem in token_violations(css) {
            failures.push(format!("{name}.css: {problem}"));
        }
    }
    for (component, sheets) in STYLES {
        for problem in token_violations(sheets[0]) {
            failures.push(format!("{component}.css: {problem}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
