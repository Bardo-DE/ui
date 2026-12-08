//! One settings key, as the derive emits it and the Settings app renders it
//! (design/22-SETTINGS.md section 9.1).

use super::KeyPath;
use serde::{Deserialize, Serialize};

use super::column::Column;
use super::control::ControlName;
use super::live_action::LiveAction;
use super::page::Page;

/// What the Settings app calls the key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Label(pub String);

/// The one-line explanation under the control.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Help(pub String);

/// A short line shown inline under the key, separate from [`Help`] (which stays behind
/// the info button): the value of [`KeySpec::note`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Note(pub String);

/// The words at a slider's two ends ("Small" and "Large"), as a Mac slider labels them: the
/// value of [`KeySpec::ends`], for a bounded key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SliderEnds {
    /// At the low end.
    pub low: Label,
    /// At the high end.
    pub high: Label,
}

/// What the Settings app calls each word of an enum key, by the stored word: `workspace_prev` is
/// "Previous workspace". Optional: a word without an entry is shown as its own words.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WordLabels(pub std::collections::BTreeMap<String, String>);

impl WordLabels {
    /// Whether no word has a label.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The label of `word`, if the schema gave one.
    pub fn of(&self, word: &str) -> Option<&str> {
        self.0.get(word).map(String::as_str)
    }
}

/// A key's group within its page, e.g. dock's "Magnification" section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Section(pub String);

/// File-only in v1 (section 5: "Advanced" = no Settings UI control) versus rendered on its
/// page. Not a `bool`: a named choice reads better at the call site.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Exposure {
    /// Rendered on its page.
    Basic,
    /// File only in v1; the Settings app renders it under a disclosure (section 9.3).
    Advanced,
}

/// Whether an agent (through bardo-settings's intents) may set a key.
///
/// Two states, not a `bool`, so a call site names the choice. A key is hands-off unless its program
/// marks it, so a schema written before the mark existed keeps every key hands-off.
///
/// Wire form: the `[[key]]` table of the schema file carries `agent = "settable"` for a
/// settable key and nothing for a hands-off one (bardo-settings reads that spelling).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentSetting {
    /// Only the person sets the key; an agent may read it.
    #[default]
    HandsOff,
    /// An agent may set the key, within its own budget and review
    /// (`design/22-SETTINGS.md` section 9.7 lists what is proposed).
    Settable,
}

impl AgentSetting {
    /// Whether this is [`AgentSetting::HandsOff`]: serde's `skip_serializing_if` hook, so the
    /// written schema names the mark only when a key is settable.
    #[must_use]
    pub fn is_hands_off(&self) -> bool {
        matches!(self, AgentSetting::HandsOff)
    }
}

/// A key's shape: what values it can hold, and so which control draws it.
///
/// Inferred from the field's own type by the derive (`crates/ui-settings-derive/src/shape.rs`):
/// a `bool` is [`KeyKind::Toggle`], a one-variant enum is [`KeyKind::Fixed`], two to five [`KeyKind::Segmented`], more
/// [`KeyKind::Menu`]; a newtype with `range` is [`KeyKind::Bounded`]; `String`, `PathBuf`,
/// `Cow<str>` or a field marked `#[settings(text)]` is [`KeyKind::Text`]; `Hex` is [`KeyKind::Colour`]; `Vec<String>` and `Vec<Word enum>` are [`KeyKind::List`]; `Vec<T>` with
/// `T: SettingsRow` is [`KeyKind::Rows`].
/// [`KeyKind::Provided`] is a field of type `Provided` with `#[settings(provided = "<capability>")]`.
/// [`KeyKind::Shortcut`] has no field-type rule yet (no settings key is a key binding today); a
/// live D-Bus module (section 9.4) constructs it directly.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "v", rename_all = "snake_case")]
pub enum KeyKind {
    /// A one-variant enum: the key exists and has its one value, with room for a second
    /// variant later (`control_center.material`'s `Sheet` for v1).
    Fixed { variant: String },
    /// A `bool`: on or off, stored as TOML `true` or `false`.
    Toggle,
    /// A three-to-five-variant enum.
    Segmented { variants: Vec<String> },
    /// A more-than-five-variant enum.
    Menu { variants: Vec<String> },
    /// A number with a floor and a ceiling, and the unit it is shown in.
    Bounded {
        min: i64,
        max: i64,
        unit: Option<String>,
    },
    /// Free text.
    Text,
    /// A colour swatch.
    Colour,
    /// A captured key chord.
    Shortcut,
    /// A rows editor over a list of the boxed kind.
    List(Box<KeyKind>),
    /// A rows editor over a list of tables, one cell per column. Derived from a `Vec<T>` field
    /// whose `T` derives `SettingsRow`.
    Rows { columns: Vec<Column> },
    /// A choice among things somebody installed (a look, a set of file icons): the stored value is
    /// `"standard"` or the id of the thing chosen. The schema does not list the choices; it names
    /// the `capability` they provide (`"look"`), and the caller that draws the key fills them in
    /// ([`KeySpec::offering`]), as a menu. Written `kind = "provided"` with `v.capability`. A
    /// reader that predates the kind refuses the schema file it is in, as it does for any kind it
    /// does not know (the file is skipped with a warning); that is why a build that reads a newer
    /// Bardo schema must be rebuilt with it.
    Provided { capability: String },
    /// An action of a live module (section 9.4): a button, not a value. Setting the key runs the
    /// action in the service. Only a live module's schema carries it; a settings file has no such
    /// key. A live module's value keys use the ordinary kinds above.
    Live { action: LiveAction },
}

/// One field of one settings domain struct.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeySpec {
    pub path: KeyPath,
    pub kind: KeyKind,
    pub default: toml::Value,
    pub label: Label,
    pub help: Help,
    pub page: Page,
    pub section: Section,
    pub exposure: Exposure,
    /// Human labels for an enum key's words; empty for every other key and for a schema written
    /// before they existed (the field is absent then).
    #[serde(default, skip_serializing_if = "WordLabels::is_empty")]
    pub labels: WordLabels,
    /// Whether an agent may set the key. Absent from a schema written before the mark existed
    /// and from every hands-off key, so both read as [`AgentSetting::HandsOff`].
    #[serde(default, skip_serializing_if = "AgentSetting::is_hands_off")]
    pub agent: AgentSetting,
    /// A short line shown inline under the key, apart from `help`, which stays behind
    /// the info button. Absent when `None`, so older schemas parse and write unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<Note>,
    /// The words at a bounded key's two ends, when its slider labels them. Wire form: `"ends":
    /// {"low": "Small", "high": "Large"}`, absent when `None`, so older schemas parse and write
    /// unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ends: Option<SliderEnds>,
    /// The control that draws the key, when its kind's default is not the one wanted: `"picture"`
    /// for a path chosen from a grid of pictures. Absent when `None`, so older schemas parse and
    /// write unchanged; a name this build does not know, or one that does not fit the kind, is
    /// ignored (see [`KeySpec::control`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub control: Option<ControlName>,
}

impl KeySpec {
    /// This key with its choices filled in, for a key of kind [`KeyKind::Provided`]: the kind
    /// becomes a [`KeyKind::Menu`] of `words` (the first is the one a person sees first, the
    /// built-in `standard`) and `labels` names them. The stored value is unchanged. Any other
    /// kind comes back as it is.
    #[must_use]
    pub fn offering(&self, words: Vec<String>, labels: WordLabels) -> KeySpec {
        match &self.kind {
            KeyKind::Provided { .. } => KeySpec {
                kind: KeyKind::Menu { variants: words },
                labels,
                ..self.clone()
            },
            _ => self.clone(),
        }
    }
}

/// Every variant count from 1 up, mapped to the [`KeyKind`] it picks (section 9.1: "a 2..=5
/// variants -> Segmented; more -> Menu"; one variant is a
/// read-only [`KeyKind::Fixed`]).
///
/// Pure: takes the words, returns the kind. The derive's `kind_of::<T>()` (`crate::schema`)
/// is the only caller that reaches for a `Word`'s variants to get them.
///
/// # Panics
///
/// Panics when `words` is empty: a settings enum has at least one variant.
#[must_use]
pub fn kind_from_variants(mut words: Vec<String>) -> KeyKind {
    match words.len() {
        0 => panic!("a settings enum needs at least one variant, got none"),
        1 => KeyKind::Fixed {
            variant: words.remove(0),
        },
        2..=5 => KeyKind::Segmented { variants: words },
        _ => KeyKind::Menu { variants: words },
    }
}

#[cfg(test)]
mod tests {
    use super::{KeyKind, kind_from_variants};

    #[test]
    fn the_variant_count_picks_the_kind() {
        // (variant count, the kind's shape)
        let cases = [
            (1, "fixed"),
            (2, "segmented"),
            (3, "segmented"),
            (5, "segmented"),
            (6, "menu"),
        ];
        for (count, want) in cases {
            let words: Vec<String> = (0..count).map(|i| format!("v{i}")).collect();
            let got = match kind_from_variants(words.clone()) {
                KeyKind::Fixed { variant } => {
                    assert_eq!(variant, words[0], "{count} variants");
                    "fixed"
                }
                KeyKind::Segmented { .. } => "segmented",
                KeyKind::Menu { .. } => "menu",
                _ => "other",
            };
            assert_eq!(got, want, "{count} variants");
        }
    }

    #[test]
    #[should_panic(expected = "at least one variant")]
    fn no_variant_panics() {
        drop(kind_from_variants(Vec::new()));
    }
}

#[cfg(test)]
mod label_tests {
    use super::{KeySpec, WordLabels};

    const OLD: &str = "path = \"a.b\"\ndefault = \"x\"\nlabel = \"B\"\nhelp = \"\"\nsection = \"\"\nexposure = \"basic\"\n[kind]\nkind = \"text\"\n[page]\nkind = \"appearance\"\n";

    #[test]
    fn a_key_written_before_labels_existed_still_reads_and_writes_without_them() {
        let spec: KeySpec = toml::from_str(OLD).expect("old schema text parses");
        assert!(spec.labels.is_empty());
        assert!(!toml::to_string(&spec).unwrap().contains("labels"));
    }

    #[test]
    fn labels_round_trip_by_word() {
        let text = format!("{OLD}[labels]\nback = \"Back\"\n");
        let spec: KeySpec = toml::from_str(&text).expect("parses");
        assert_eq!(spec.labels.of("back"), Some("Back"));
        assert_eq!(spec.labels.of("other"), None);
        let again: KeySpec = toml::from_str(&toml::to_string(&spec).unwrap()).unwrap();
        assert_eq!(again.labels, WordLabels(spec.labels.0.clone()));
    }
}

#[cfg(test)]
mod agent_tests {
    use super::{AgentSetting, KeySpec};

    const OLD: &str = "path = \"a.b\"\ndefault = \"x\"\nlabel = \"B\"\nhelp = \"\"\nsection = \"\"\nexposure = \"basic\"\n[kind]\nkind = \"text\"\n[page]\nkind = \"appearance\"\n";

    #[test]
    fn a_key_written_before_the_mark_existed_is_hands_off_and_stays_unmarked() {
        let spec: KeySpec = toml::from_str(OLD).expect("old schema text parses");
        assert_eq!(spec.agent, AgentSetting::HandsOff);
        assert!(!toml::to_string(&spec).unwrap().contains("agent"));
    }

    #[test]
    fn a_settable_key_is_written_and_read_as_agent_settable() {
        let spec: KeySpec = toml::from_str(&format!("agent = \"settable\"\n{OLD}")).unwrap();
        assert_eq!(spec.agent, AgentSetting::Settable);
        let text = toml::to_string(&spec).unwrap();
        assert!(text.contains("agent = \"settable\""), "{text}");
        assert_eq!(toml::from_str::<KeySpec>(&text).unwrap(), spec);
    }

    #[test]
    fn an_unknown_word_is_an_error_not_a_silent_hands_off() {
        let text = format!("agent = \"always\"\n{OLD}");
        toml::from_str::<KeySpec>(&text).unwrap_err();
    }
}

#[cfg(test)]
mod provided_tests {
    use super::{KeyKind, KeySpec, WordLabels};
    use crate::schema::Control;

    const PROVIDED: &str = "path = \"appearance.look\"\ndefault = \"standard\"\nlabel = \"Look\"\nhelp = \"\"\nsection = \"\"\nexposure = \"basic\"\n[kind]\nkind = \"provided\"\n[kind.v]\ncapability = \"look\"\n[page]\nkind = \"appearance\"\n";

    #[test]
    fn a_provided_key_is_written_with_its_capability_and_read_back() {
        let spec: KeySpec = toml::from_str(PROVIDED).expect("parses");
        assert_eq!(
            spec.kind,
            KeyKind::Provided {
                capability: "look".to_owned()
            }
        );
        let text = toml::to_string(&spec).unwrap();
        assert!(text.contains("kind = \"provided\""), "{text}");
        assert!(text.contains("capability = \"look\""), "{text}");
        assert_eq!(toml::from_str::<KeySpec>(&text).unwrap(), spec);
        // It is drawn as a menu.
        assert_eq!(spec.kind.default_control(), Control::Menu);
        assert_eq!(spec.control(), Control::Menu);
    }

    #[test]
    fn offering_fills_the_choices_and_leaves_other_kinds_alone() {
        let spec: KeySpec = toml::from_str(PROVIDED).expect("parses");
        let labels = WordLabels(
            [("standard", "Standard"), ("org.example.Paper", "Paper")]
                .into_iter()
                .map(|(word, label)| (word.to_owned(), label.to_owned()))
                .collect(),
        );
        let words = vec!["standard".to_owned(), "org.example.Paper".to_owned()];
        let filled = spec.offering(words.clone(), labels.clone());
        assert_eq!(filled.kind, KeyKind::Menu { variants: words });
        assert_eq!(filled.labels, labels);
        assert_eq!(filled.default, spec.default);
        assert_eq!(filled.path, spec.path);
        let text: KeySpec = toml::from_str(&PROVIDED.replace(
            "[kind]\nkind = \"provided\"\n[kind.v]\ncapability = \"look\"\n",
            "[kind]\nkind = \"text\"\n",
        ))
        .expect("parses");
        assert_eq!(text.offering(vec!["x".to_owned()], labels), text);
    }

    #[test]
    fn a_kind_this_build_does_not_know_refuses_the_key() {
        // Unchanged behaviour: an unknown kind makes the schema file unreadable to an old reader,
        // which skips the whole file with a warning (`discover`).
        let text = PROVIDED.replace("provided", "hologram");
        toml::from_str::<KeySpec>(&text).unwrap_err();
    }
}

#[cfg(test)]
mod control_tests {
    use super::KeySpec;
    use crate::schema::{Control, ControlName};

    const OLD: &str = "path = \"a.b\"\ndefault = \"x\"\nlabel = \"B\"\nhelp = \"\"\nsection = \"\"\nexposure = \"basic\"\n[kind]\nkind = \"text\"\n[page]\nkind = \"appearance\"\n";

    #[test]
    fn a_key_written_before_controls_existed_has_none_and_stays_without() {
        let spec: KeySpec = toml::from_str(OLD).expect("old schema text parses");
        assert_eq!(spec.control, None);
        assert_eq!(spec.control(), Control::Text);
        assert!(!toml::to_string(&spec).unwrap().contains("control"));
    }

    #[test]
    fn a_named_control_is_written_and_read_back() {
        let spec: KeySpec = toml::from_str(&format!("control = \"picture\"\n{OLD}")).unwrap();
        assert_eq!(spec.control, Some(ControlName("picture".to_owned())));
        assert_eq!(spec.control(), Control::Picture);
        let text = toml::to_string(&spec).unwrap();
        assert!(text.contains("control = \"picture\""), "{text}");
        assert_eq!(toml::from_str::<KeySpec>(&text).unwrap(), spec);
    }
}
