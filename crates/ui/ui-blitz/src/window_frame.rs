//! A window's frame effects, asked of the compositor through the desktop host: once the window
//! exists, the host may make the window's frame object, and the compositor is then told the
//! radius of the window's own drawn edge. With no host, or a host with nothing to offer for the
//! window, nothing is asked and nothing is shown.

use crate::desktop::{DesktopHost, WindowFrame as FrameObject};
use dioxus_native::winit::window::Window;
use ui_components::style::tokens::shape::Radius;

/// What one window has told the compositor about its frame.
#[derive(Default)]
pub(crate) struct WindowFrame {
    state: State,
}

impl std::fmt::Debug for WindowFrame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WindowFrame")
            .field("state", &self.state)
            .finish()
    }
}

/// How far the asking has got.
#[derive(Default)]
enum State {
    /// Not tried yet.
    #[default]
    Unasked,
    /// The compositor has the window's object, kept until the window goes.
    Told(Box<dyn FrameObject>),
    /// No host, no such object, or a refusal: left as it was.
    Declined,
}

impl std::fmt::Debug for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            State::Unasked => "Unasked",
            State::Told(_) => "Told",
            State::Declined => "Declined",
        })
    }
}

/// The corner radius a window's edge is drawn with, in logical pixels: `--r-window`, the token the
/// stylesheet reads. A titlebar-only window's `--r-window-plain` is the same number, so one value
/// serves every window; if a look gives it its own, this takes the window's kind.
fn window_radius() -> u32 {
    u32::from(Radius::Window.px())
}

impl WindowFrame {
    /// Tell the compositor, once, and again if the radius has changed. Cheap after the first.
    pub(crate) fn tell(&mut self, window: &dyn Window, host: Option<&dyn DesktopHost>) {
        let radius = window_radius();
        match &mut self.state {
            State::Unasked => {
                self.state = match host.map(|host| host.window_frame(window)) {
                    Some(Ok(Some(mut told))) => match told.set_radius(radius) {
                        Ok(()) => State::Told(told),
                        Err(_) => State::Declined,
                    },
                    Some(Ok(None) | Err(_)) | None => State::Declined,
                };
            }
            State::Told(told) => {
                if told.set_radius(radius).is_err() {
                    self.state = State::Declined;
                }
            }
            State::Declined => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_radius_is_the_stylesheets_token() {
        assert_eq!(window_radius(), 10);
    }
}
