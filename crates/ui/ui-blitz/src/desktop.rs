//! What a desktop supplies to the renderer: the seam [`DesktopHost`].
//!
//! The library takes values and the host reads the desktop. A launch with no host is the plain
//! winit path: a window is raised through winit, nothing is asked of the compositor about its
//! frame, and the keymap comes from the platform's conventions. A host, installed with
//! [`AppConfig::with_desktop`](crate::AppConfig::with_desktop), adds what one desktop offers
//! beyond that: raising a Wayland window with an activation token on the app's own connection,
//! telling the compositor how a window's frame is drawn, and reading the desktop's own shortcut
//! settings for the keymap.

use dioxus_native::winit::window::Window;
use keymap::Platform;
use std::error::Error;
use std::fmt::Debug;
use ui_components::keys::KeySource;

/// Why a host could not do what it was asked; the library falls back to the plain path.
pub type HostError = Box<dyn Error + Send + Sync>;

/// A desktop's integration with the renderer. Every method has the plain answer as its default,
/// so a host implements the ones its desktop offers.
pub trait DesktopHost: Debug + Send + Sync {
    /// Raise `window` and give it the keyboard with the activation `token`, a launcher's or a
    /// notification click's. Called only for a Wayland window and a non-empty token; on `Err`
    /// the window is raised through winit instead, which a Wayland compositor ignores.
    ///
    /// # Errors
    ///
    /// Whatever kept the request from reaching the compositor.
    fn activate(&self, window: &dyn Window, token: &str) -> Result<(), HostError> {
        let _ = (window, token);
        Err("this host does not activate windows".into())
    }

    /// The compositor-side object of `window`'s frame, made once the window exists: `Ok(None)`
    /// when the window or the compositor has no such thing, in which case the window is drawn as
    /// it always was and the host is not asked again.
    ///
    /// # Errors
    ///
    /// Whatever kept the object from being made; the host is not asked again for this window.
    fn window_frame(&self, window: &dyn Window) -> Result<Option<Box<dyn WindowFrame>>, HostError> {
        let _ = window;
        Ok(None)
    }

    /// The keymap source for `platform`, which the library detected from the environment read
    /// through `var`. The default is the platform's conventions alone.
    fn key_source(&self, platform: Platform, var: &dyn Fn(&str) -> Option<String>) -> KeySource {
        let _ = var;
        KeySource::conventions(platform)
    }
}

/// One window's frame object on the compositor, alive until it is dropped.
pub trait WindowFrame {
    /// Tell the compositor the window's edge is drawn with corners of `radius` logical pixels,
    /// applying at the window's next commit. Asked on every frame, so a radius already sent
    /// should cost nothing.
    ///
    /// # Errors
    ///
    /// Whatever kept the request from reaching the compositor; the window is not asked again.
    fn set_radius(&mut self, radius: u32) -> Result<(), HostError>;
}
