use super::chord::SwitchChord;
use super::menu_link::{DesktopSpace, LinkChange, Linking};
use super::menu_pick::{SpacePick, Then, apply, delete_words, rows};
use super::open_menu::Showing;
use dioxus::prelude::{Key, Modifiers, NamedKey};
use keymap::{Desktop, Platform};
use ui_components::components::menus::item::item::MenuItem;
use ui_style::appearance::theme::Theme;
use ui_style::space::look::SpaceLook;

fn key(text: &str) -> Key {
    Key::Character(text.to_string())
}

#[test]
fn only_the_platforms_primary_modifier_and_a_digit_from_one_to_nine_switches() {
    let kde = Platform::Linux {
        desktop: Desktop::Kde,
    };
    let ours = Platform::Linux {
        desktop: Desktop::Ours,
    };
    // (chord, platform, key, modifiers, the number asked for)
    let cases = [
        (
            SwitchChord::Primary,
            ours,
            key("1"),
            Modifiers::META,
            Some(1),
        ),
        (
            SwitchChord::Primary,
            ours,
            key("9"),
            Modifiers::META,
            Some(9),
        ),
        (SwitchChord::Primary, ours, key("0"), Modifiers::META, None),
        (
            SwitchChord::Primary,
            ours,
            key("1"),
            Modifiers::CONTROL,
            None,
        ),
        (
            SwitchChord::Primary,
            ours,
            key("1"),
            Modifiers::META | Modifiers::SHIFT,
            None,
        ),
        (
            SwitchChord::Primary,
            ours,
            key("1"),
            Modifiers::empty(),
            None,
        ),
        (SwitchChord::Primary, ours, key("a"), Modifiers::META, None),
        (SwitchChord::Primary, ours, key("12"), Modifiers::META, None),
        (
            SwitchChord::Primary,
            ours,
            Key::Named(NamedKey::Enter),
            Modifiers::META,
            None,
        ),
        (
            SwitchChord::Primary,
            kde,
            key("3"),
            Modifiers::CONTROL,
            Some(3),
        ),
        (SwitchChord::Primary, kde, key("3"), Modifiers::META, None),
        (
            SwitchChord::Primary,
            Platform::Windows,
            key("5"),
            Modifiers::CONTROL,
            Some(5),
        ),
        (SwitchChord::Unbound, ours, key("3"), Modifiers::META, None),
        (
            SwitchChord::Unbound,
            kde,
            key("3"),
            Modifiers::CONTROL,
            None,
        ),
        (
            SwitchChord::Unbound,
            ours,
            key("3"),
            Modifiers::empty(),
            None,
        ),
    ];
    for (chord, platform, pressed, modifiers, want) in cases {
        let got = chord
            .pressed(platform, &pressed, modifiers)
            .map(keymap::SpaceNumber::get);
        assert_eq!(
            got, want,
            "{chord:?} {platform:?} {pressed:?} {modifiers:?}"
        );
    }
}

#[test]
fn the_hint_beside_a_dot_is_the_chord_and_its_place() {
    // (chord, index, glyphs)
    const CASES: &[(SwitchChord, usize, &str)] = &[
        (SwitchChord::Primary, 0, "\u{2318}1"),
        (SwitchChord::Primary, 8, "\u{2318}9"),
        (SwitchChord::Primary, 9, ""),
        (SwitchChord::Unbound, 0, ""),
    ];
    for &(chord, index, glyphs) in CASES {
        assert_eq!(chord.shortcut(index).glyphs(), glyphs, "{chord:?} {index}");
    }
}

fn titles(items: &[MenuItem<SpacePick<u8>>]) -> Vec<String> {
    items
        .iter()
        .map(|item| match item {
            MenuItem::Item { title, .. }
            | MenuItem::Submenu { title, .. }
            | MenuItem::Header(title)
            | MenuItem::Info { title, .. } => title.clone(),
            MenuItem::Separator => "-".to_owned(),
            MenuItem::Swatches(row) => row.title.clone(),
        })
        .collect()
}

#[test]
fn the_menu_lists_the_rows_in_the_agreed_order_and_delete_only_beside_another_space() {
    let slot = vec![MenuItem::new(7u8, "Mine")];
    let look = SpaceLook::default();
    let many = titles(&rows(&look, 2, slot.clone(), Linking::Off));
    assert_eq!(
        many,
        [
            "Edit Space\u{2026}",
            "Appearance",
            "Mine",
            "-",
            "New Space",
            "Delete Space\u{2026}"
        ]
    );
    let one = titles(&rows(&look, 1, slot, Linking::Off));
    assert_eq!(one.last().map(String::as_str), Some("New Space"));
    assert!(!one.iter().any(|title| title.starts_with("Delete")));
}

#[test]
fn the_app_slot_keeps_its_own_values() {
    let slot = vec![MenuItem::Submenu {
        title: "Accounts".into(),
        image: None,
        availability: ui_core::vocab::Availability::Enabled,
        children: vec![MenuItem::new(3u8, "Ada")],
    }];
    let items = rows(&SpaceLook::default(), 2, slot, Linking::Off);
    let MenuItem::Submenu { children, .. } = &items[2] else {
        panic!("the slot is the third row");
    };
    assert_eq!(
        children[0],
        MenuItem::new(SpacePick::App(3u8), "Ada"),
        "a pick from the slot reaches the app wrapped"
    );
}

#[test]
fn a_pick_opens_a_part_changes_the_look_or_is_the_apps() {
    let look = SpaceLook::default();
    let dark = Then::<u8>::Kept(SpaceLook {
        theme: Theme::Dark,
        ..look.clone()
    });
    // (pick, what it asks)
    let cases: Vec<(SpacePick<u8>, Then<u8>)> = vec![
        (SpacePick::Edit, Then::Open(Showing::Edit)),
        (SpacePick::Delete, Then::Open(Showing::Delete)),
        (SpacePick::New, Then::NewSpace),
        (SpacePick::Theme(Theme::Dark), dark),
        (SpacePick::App(4), Then::App(4)),
    ];
    for (pick, want) in cases {
        assert_eq!(apply(pick.clone(), &look), want, "{pick:?}");
    }
}

#[test]
fn the_delete_question_names_the_space_and_what_is_kept() {
    // (name, title)
    const CASES: &[(&str, &str)] = &[
        ("Work", "Delete \u{201c}Work\u{201d}?"),
        ("  Home ", "Delete \u{201c}Home\u{201d}?"),
        ("", "Delete this Space?"),
        ("   ", "Delete this Space?"),
    ];
    for &(name, title) in CASES {
        let (said, body) = delete_words(name, "Your mail");
        assert_eq!(said, title);
        assert!(
            body.starts_with("Your mail won\u{2019}t be deleted"),
            "{body}"
        );
    }
}

fn desktop() -> Vec<DesktopSpace> {
    vec![
        DesktopSpace {
            id: "work".into(),
            name: "Work".into(),
        },
        DesktopSpace {
            id: "home".into(),
            name: "Home".into(),
        },
    ]
}

#[test]
fn link_rows_list_the_desktop_spaces_and_unlink_shows_only_while_linked() {
    use ui_core::vocab::Check::{Off, On};
    let desktop = desktop();
    let unlinked = rows::<u8>(
        &SpaceLook::default(),
        2,
        Vec::new(),
        Linking::Offered {
            current: None,
            desktop: &desktop,
        },
    );
    assert_eq!(
        titles(&unlinked),
        [
            "Edit Space\u{2026}",
            "Appearance",
            "Link to\u{2026}",
            "-",
            "New Space",
            "Delete Space\u{2026}"
        ]
    );
    let MenuItem::Submenu { children, .. } = &unlinked[2] else {
        panic!("Link to... is a submenu");
    };
    assert_eq!(
        titles(children),
        ["Work", "Home", "-", "New Desktop Space\u{2026}"]
    );
    let linked = rows::<u8>(
        &SpaceLook::default(),
        2,
        Vec::new(),
        Linking::Offered {
            current: Some("home"),
            desktop: &desktop,
        },
    );
    assert_eq!(titles(&linked)[3], "Unlink");
    let MenuItem::Submenu { children, .. } = &linked[2] else {
        panic!("Link to... is a submenu");
    };
    let checks: Vec<ui_core::vocab::Check> = children
        .iter()
        .filter_map(|item| match item {
            MenuItem::Item { check, .. } => Some(check.unwrap_or(ui_core::vocab::Check::Off)),
            _ => None,
        })
        .collect();
    assert_eq!(
        checks,
        [Off, On, Off],
        "the linked Space is the one checked"
    );
}

#[test]
fn a_menu_with_no_desktop_has_no_link_rows() {
    let off = titles(&rows::<u8>(
        &SpaceLook::default(),
        2,
        Vec::new(),
        Linking::Off,
    ));
    assert!(
        !off.iter()
            .any(|title| title.contains("Link") || title == "Unlink"),
        "{off:?}"
    );
}

#[test]
fn link_picks_become_link_changes() {
    let look = SpaceLook::default();
    let table: [(SpacePick<u8>, Then<u8>); 3] = [
        (
            SpacePick::Link("work".into()),
            Then::Link(LinkChange::Linked("work".into())),
        ),
        (SpacePick::Unlink, Then::Link(LinkChange::Unlinked)),
        (
            SpacePick::NewDesktopSpace,
            Then::Link(LinkChange::NewDesktopSpace),
        ),
    ];
    for (pick, want) in table {
        assert_eq!(apply(pick.clone(), &look), want, "{pick:?}");
    }
}
