//! A person's choices plus the desktop's answer, resolved to the three attributes a `.ds` root
//! carries.
//!
//! Always explicit: a root never says "system" and never leans on a media query
//! (design/05-MOTION.md section 9 rule 11).

use crate::appearance::accent::Accent;
use crate::appearance::motion::Motion;
use crate::appearance::theme::Theme;
use crate::appearance::transparency::Transparency;
use crate::appearance::{
    appearance::Appearance,
    motion::MotionLevel,
    system::{Contrast, SystemSettings},
    theme::Scheme,
};
use base_words::Word;

/// What a `.ds` root is drawn as.
#[derive(Debug, Clone, PartialEq, Eq, Copy, Hash)]
pub struct Resolved {
    /// The palette.
    pub scheme: Scheme,
    /// The card's accent.
    pub accent: Accent,
    /// The motion level.
    pub motion: MotionLevel,
    /// The desktop's contrast preference; a root writes `data-contrast` only for `High`.
    pub contrast: Contrast,
    /// `appearance.transparency`; a root writes `data-transparency` only for `Reduced`.
    pub transparency: Transparency,
}

impl Resolved {
    /// `data-theme`, `data-accent` and `data-motion` with their values, in that order.
    #[must_use]
    pub fn attrs(&self) -> [(&'static str, &'static str); 3] {
        [
            ("data-theme", self.scheme.slug()),
            ("data-accent", self.accent.slug()),
            ("data-motion", self.motion.slug()),
        ]
    }
}

/// Resolve `app`'s choices against the Space's own theme and the desktop's preferences.
///
/// `look_theme` is the active [`crate::SpaceLook`]'s theme; `System` in either place defers to
/// `system`, and `Motion::Standard` becomes `Reduced` when the desktop asks for reduced motion.
///
/// A Space that names its own theme wins over the app's: a Space's mode is `S`'s per-Space
/// rule and `system` there means "the viewer's scheme" (`S:1157-1159`), which is the app's
/// choice before it is the desktop's. Whether the shell honours a per-workspace theme is
/// design/03-COLOR.md open decision 13; this is the proposed reading.
#[must_use]
pub fn resolve(app: Appearance, look_theme: Theme, system: SystemSettings) -> Resolved {
    let scheme = explicit(look_theme)
        .or_else(|| explicit(app.theme))
        .unwrap_or(system.scheme);
    let motion = match (app.motion, system.reduced_motion) {
        (Motion::Reduced, _) | (Motion::Standard, true) => MotionLevel::Reduced,
        (Motion::Standard, false) => MotionLevel::Standard,
    };
    Resolved {
        scheme,
        accent: app.accent,
        motion,
        contrast: system.contrast,
        transparency: app.transparency,
    }
}

/// The scheme a theme names, or `None` for "follow".
fn explicit(theme: Theme) -> Option<Scheme> {
    match theme {
        Theme::System => None,
        Theme::Light => Some(Scheme::Light),
        Theme::Dark => Some(Scheme::Dark),
    }
}

#[cfg(test)]
mod tests {
    use super::{Resolved, resolve};
    use crate::appearance::accent::Accent;
    use crate::appearance::motion::Motion;
    use crate::appearance::theme::Theme;
    use crate::appearance::transparency::Transparency;
    use crate::appearance::{
        appearance::Appearance,
        motion::MotionLevel,
        system::{Contrast, SystemSettings},
        theme::Scheme,
    };

    const fn prefs(scheme: Scheme, reduced_motion: bool) -> SystemSettings {
        SystemSettings {
            scheme,
            reduced_motion,
            contrast: Contrast::Normal,
        }
    }

    #[test]
    fn the_space_then_the_app_then_the_desktop_decide() {
        const NO_PREFERENCE: bool = false;
        const REDUCE: bool = true;
        #[rustfmt::skip]
        const CASES: &[(&str, Theme, Motion, Theme, SystemSettings, Scheme, MotionLevel)] = &[
            ("all follow: desktop dark", Theme::System, Motion::Standard, Theme::System, prefs(Scheme::Dark, NO_PREFERENCE), Scheme::Dark, MotionLevel::Standard),
            ("app light over a dark desktop", Theme::Light, Motion::Standard, Theme::System, prefs(Scheme::Dark, NO_PREFERENCE), Scheme::Light, MotionLevel::Standard),
            ("space dark over an app light", Theme::Light, Motion::Standard, Theme::Dark, prefs(Scheme::Light, NO_PREFERENCE), Scheme::Dark, MotionLevel::Standard),
            ("space light over a dark desktop", Theme::System, Motion::Standard, Theme::Light, prefs(Scheme::Dark, REDUCE), Scheme::Light, MotionLevel::Reduced),
            ("standard under the desktop's reduce", Theme::System, Motion::Standard, Theme::System, prefs(Scheme::Light, REDUCE), Scheme::Light, MotionLevel::Reduced),
            ("explicit reduced over a desktop with no preference", Theme::Dark, Motion::Reduced, Theme::System, prefs(Scheme::Light, NO_PREFERENCE), Scheme::Dark, MotionLevel::Reduced),
            ("explicit reduced under reduce", Theme::System, Motion::Reduced, Theme::System, prefs(Scheme::Light, REDUCE), Scheme::Light, MotionLevel::Reduced),
        ];
        for &(name, theme, motion, look, system, scheme, level) in CASES {
            let app = Appearance {
                theme,
                accent: Accent::Green,
                motion,
                ..Appearance::default()
            };
            let got = resolve(app, look, system);
            let want = Resolved {
                scheme,
                accent: Accent::Green,
                motion: level,
                contrast: Contrast::Normal,
                transparency: Transparency::System,
            };
            assert_eq!(got, want, "{name}");
        }
    }

    #[test]
    fn attrs_are_always_explicit() {
        let resolved = Resolved {
            scheme: Scheme::Dark,
            accent: Accent::Purple,
            motion: MotionLevel::Reduced,
            contrast: Contrast::Normal,
            transparency: Transparency::System,
        };
        assert_eq!(
            resolved.attrs(),
            [
                ("data-theme", "dark"),
                ("data-accent", "purple"),
                ("data-motion", "reduced")
            ]
        );
    }

    #[test]
    fn transparency_is_the_apps_choice_and_marks_a_root_only_when_reduced() {
        for (transparency, attribute) in [
            (Transparency::System, None),
            (Transparency::Reduced, Some("reduced")),
        ] {
            let app = Appearance {
                transparency,
                ..Appearance::default()
            };
            let got = resolve(app, Theme::System, SystemSettings::default());
            assert_eq!(got.transparency, transparency);
            assert_eq!(got.transparency.attribute(), attribute);
        }
    }
}
