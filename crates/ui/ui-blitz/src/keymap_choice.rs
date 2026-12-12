//! Which keymap source a launch uses: the one the environment names, or the one the app gave.

use crate::desktop::DesktopHost;
use keymap::{ChangeCallback, HostOs, Keymap, KeymapSource, Platform, SourceError, Watch};
use std::fmt;
use std::sync::Arc;
use ui_components::keys::KeySource;

/// The platform the lookup describes (`BARDO_KEYMAP_PLATFORM` wins).
fn platform_of(var: &impl Fn(&str) -> Option<String>) -> Platform {
    keymap::detect(HostOs::compiled(), var)
}

type SharedSource = Arc<dyn KeymapSource + Send + Sync>;

/// Where an app's keymap comes from.
#[derive(Clone, Default)]
pub(crate) enum KeymapChoice {
    /// The platform's own: the chord keymap's detection, and for that platform the desktop host's
    /// source if one is installed, else the platform's conventions.
    #[default]
    Detected,
    /// The app's source (a key remap, say), for the detected platform.
    Given(SharedSource),
    /// The app's source and the platform it serves.
    GivenFor(Platform, SharedSource),
}

impl KeymapChoice {
    /// The source to launch with, reading the environment through `var`.
    pub(crate) fn resolve(
        self,
        var: &impl Fn(&str) -> Option<String>,
        host: Option<&dyn DesktopHost>,
    ) -> KeySource {
        match self {
            KeymapChoice::Detected => {
                let platform = platform_of(var);
                match host {
                    Some(host) => host.key_source(platform, var),
                    None => KeySource::conventions(platform),
                }
            }
            KeymapChoice::Given(source) => {
                KeySource::new(platform_of(var), Box::new(Shared(source)))
            }
            KeymapChoice::GivenFor(platform, source) => {
                KeySource::new(platform, Box::new(Shared(source)))
            }
        }
    }
}

impl fmt::Debug for KeymapChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KeymapChoice::Detected => f.write_str("Detected"),
            KeymapChoice::Given(_) => f.write_str("Given"),
            KeymapChoice::GivenFor(platform, _) => write!(f, "GivenFor({platform:?})"),
        }
    }
}

/// A shared source as a source, so a clonable config can hand a window its own box.
struct Shared(SharedSource);

impl KeymapSource for Shared {
    fn load(&self, platform: Platform) -> Result<Keymap, SourceError> {
        self.0.load(platform)
    }

    fn watch(&self, on_change: ChangeCallback) -> Result<Watch, SourceError> {
        self.0.watch(on_change)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use keymap::{ConventionSource, Desktop};

    #[test]
    fn a_given_source_takes_the_detected_platform_or_the_one_named() {
        let given: SharedSource = Arc::new(ConventionSource);
        let env = |name: &str| (name == "BARDO_KEYMAP_PLATFORM").then(|| "windows".to_owned());
        let ours = Platform::Linux {
            desktop: Desktop::Ours,
        };
        let by_env = KeymapChoice::Given(Arc::clone(&given)).resolve(&env, None);
        let named = KeymapChoice::GivenFor(ours, given).resolve(&env, None);
        assert_eq!(by_env.platform(), Platform::Windows);
        assert_eq!(named.platform(), ours);
        named.load().unwrap();
    }
}
