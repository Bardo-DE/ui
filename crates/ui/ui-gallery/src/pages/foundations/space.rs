//! Space: the Space editor bound to the gallery's own Space, the frame tokens it derives, its
//! contrast readout, and the eight presets as Space dots.

use crate::axes::{Axes, PresetIndex};
use crate::pages::{Caption, Section};
use dioxus::prelude::*;
use ui_components::components::controls::chip::{Chip, ChipVariant};
use ui_components::prelude::*;
use ui_components::style::space::frame_vars::FrameVars;
use ui_components::style::space::palette::readout::readout;
use ui_spaces::prelude::{DotFace, SpaceDot, SpaceEditor};
use ui_spaces::space_editor::DotIndex;
use ui_spaces::space_editor::rows::{EditorFrame, MeasuredIn, MotionChoice};

/// The Space page.
#[component]
pub fn SpacePage() -> Element {
    let mut axes = use_context::<Signal<Axes>>();
    let scheme = use_scope().scheme;
    let (look, preset) = {
        let axes = axes.read();
        (axes.look.clone(), axes.preset)
    };
    let frame = FrameVars::of(&look, scheme);
    let mut renamed = use_signal(|| None::<String>);
    let name = renamed().unwrap_or_else(|| preset.label());
    let motion = axes.read().motion;
    let checks = readout(&look, scheme);
    rsx! {
        Section { title: "Presets", note: "The eight presets as colour swatches (the editor's face), then as the sidebar foot draws them: small dots, the current one larger and in ink. Picking one resets the Space; the toolbar's Space menu does the same.",
            div { class: "g-row",
                for (index , candidate) in PresetIndex::all().enumerate() {
                    SpaceDot {
                        key: "{index}",
                        name: candidate.label(),
                        frame: FrameVars::of(&candidate.look(), scheme),
                        selection: candidate == preset,
                        shortcut: Shortcut(vec![ShortcutKey::Ctrl, ShortcutKey::Char(char::from(b'1' + candidate.0))]),
                        onclick: move |()| axes.with_mut(|axes| *axes = axes.clone().with_preset(candidate)),
                    }
                }
            }
            div { class: "g-row",
                for (index , candidate) in PresetIndex::all().enumerate() {
                    SpaceDot {
                        key: "{index}",
                        face: DotFace::Foot,
                        name: candidate.label(),
                        frame: FrameVars::of(&candidate.look(), scheme),
                        selection: candidate == preset,
                        shortcut: Shortcut(vec![ShortcutKey::Ctrl, ShortcutKey::Char(char::from(b'1' + candidate.0))]),
                        onclick: move |()| axes.with_mut(|axes| *axes = axes.clone().with_preset(candidate)),
                    }
                }
            }
        }
        Section { title: "SpaceEditor", note: "Edits the Space the whole gallery is framed in: drag a dot, change the grain, pick a preset. Rename it in the title; the Motion row drives the gallery's motion; the readout measures each scheme the Space's theme can show.",
            SpaceEditor {
                look: look.clone(),
                scheme,
                active_dot: DotIndex(0),
                name: Some(name),
                onchange: move |next| axes.with_mut(|axes| axes.look = next),
                on_rename: move |next: String| renamed.set(Some(next)),
                motion: MotionChoice { level: motion, on_motion: EventHandler::new(move |next| axes.with_mut(|axes| axes.motion = next)) },
                measured: MeasuredIn::EachScheme,
            }
        }
        Section { title: "SpaceEditor, frameless", note: "frame: EditorFrame::Frameless draws no card of its own, for a host that is a surface already (a Sheet): the host here is a plain panel that sets the padding.",
            div { style: "width:320px; padding:var(--s-16); background:var(--raise); border-radius:var(--r-menu); box-shadow:var(--shadow-sheet)",
                SpaceEditor {
                    look,
                    scheme,
                    active_dot: DotIndex(0),
                    onchange: move |next| axes.with_mut(|axes| axes.look = next),
                    frame: EditorFrame::Frameless,
                }
            }
        }
        Section { title: "Contrast readout", note: "ui_components::style::space::palette::readout::readout for this Space in the current scheme: the four gates every pick is held to.",
            div { class: "g-row",
                for check in checks {
                    Chip {
                        variant: ChipVariant::Status(check.clears()),
                        text: format!("{}: {:.2} (needs {})", check.label, check.measured, check.need),
                    }
                }
            }
        }
        Section { title: "Frame tokens", note: "FrameVars::of(look, scheme): what the root writes inline.",
            div { class: "g-grid3",
                Caption { name: "--f-ink", code: frame.ink.clone() }
                Caption { name: "--f-ink-soft", code: frame.ink_soft.clone() }
                Caption { name: "--f-ink-faint", code: frame.ink_faint.clone() }
                Caption { name: "--f-pill", code: frame.pill.clone() }
                Caption { name: "--f-pill-hover", code: frame.pill_hover.clone() }
                Caption { name: "--f-line", code: frame.line.clone() }
                Caption { name: "--f-solid", code: frame.solid.clone() }
                Caption { name: "--f-grain", code: frame.grain_opacity.clone() }
            }
            Caption { name: "--f-grad", code: frame.gradient }
            div { class: "g-row",
                for (name , var) in [("ink", "--f-ink"), ("soft", "--f-ink-soft"), ("faint", "--f-ink-faint"), ("pill", "--f-pill"), ("hover", "--f-pill-hover"), ("solid", "--f-solid")] {
                    div { class: "g-col",
                        div { class: "g-chip-swatch", style: "background:var({var})" }
                        span { class: "g-code", "{name}" }
                    }
                }
            }
        }
    }
}
