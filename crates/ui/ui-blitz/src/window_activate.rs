//! Raising a window that exists, with or without an activation token. A minimized window is
//! restored first (Wayland has no such request: there the activation is what brings it back).
//! On X11, and with no
//! token, it is winit's `focus_window` (`_NET_ACTIVE_WINDOW`); on Wayland a token is the only
//! way to ask, and it goes to the desktop host (`crate::desktop::DesktopHost::activate`), which
//! hands it to the compositor for the window's own surface. With no host, or a request that
//! cannot be sent, it falls back to `focus_window`, which a Wayland compositor ignores.

use crate::desktop::DesktopHost;
use dioxus_native::winit::window::Window;
use raw_window_handle::{HasDisplayHandle, RawDisplayHandle};

/// How a window is raised.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Route {
    /// Ask winit.
    Focus,
    /// Hand the compositor this token for the window's surface.
    Token(String),
}

/// A token travels only on Wayland, and an empty one is no token.
fn route(token: Option<String>, display: Option<RawDisplayHandle>) -> Route {
    match (token, display) {
        (Some(token), Some(RawDisplayHandle::Wayland(_))) if !token.is_empty() => {
            Route::Token(token)
        }
        _ => Route::Focus,
    }
}

/// What raising does to a window.
trait Raised {
    /// Take it out of the minimized state, if it is there.
    fn restore(&self);
    /// Ask the window system for the focus.
    fn focus(&self);
    /// Hand the compositor `token` for it; whether that was sent.
    fn activate(&self, token: &str) -> bool;
}

struct Live<'a> {
    window: &'a dyn Window,
    host: Option<&'a dyn DesktopHost>,
}

impl Raised for Live<'_> {
    fn restore(&self) {
        self.window.set_minimized(false);
    }

    fn focus(&self) {
        self.window.focus_window();
    }

    fn activate(&self, token: &str) -> bool {
        self.host
            .is_some_and(|host| host.activate(self.window, token).is_ok())
    }
}

/// Raise `window`; with `token`, as the activation the compositor was handed it for.
pub(crate) fn raise(window: &dyn Window, token: Option<String>, host: Option<&dyn DesktopHost>) {
    let display = window.display_handle().ok().map(|handle| handle.as_raw());
    perform(&Live { window, host }, route(token, display));
}

fn perform(window: &impl Raised, route: Route) {
    window.restore();
    match route {
        Route::Focus => window.focus(),
        Route::Token(token) => {
            if !window.activate(&token) {
                window.focus();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use raw_window_handle::{WaylandDisplayHandle, XlibDisplayHandle};
    use std::ptr::NonNull;

    fn wayland() -> RawDisplayHandle {
        RawDisplayHandle::Wayland(WaylandDisplayHandle::new(NonNull::dangling()))
    }

    fn x11() -> RawDisplayHandle {
        RawDisplayHandle::Xlib(XlibDisplayHandle::new(None, 0))
    }

    fn token(raw: &str) -> String {
        raw.to_owned()
    }

    /// What was asked of a window, in order; `.1` is whether the token can be sent.
    struct Asked(std::cell::RefCell<Vec<&'static str>>, bool);

    impl Raised for Asked {
        fn restore(&self) {
            self.0.borrow_mut().push("restore");
        }

        fn focus(&self) {
            self.0.borrow_mut().push("focus");
        }

        fn activate(&self, _token: &str) -> bool {
            self.0.borrow_mut().push("activate");
            self.1
        }
    }

    #[test]
    fn a_raise_restores_a_minimized_window_before_it_asks_for_the_focus() {
        let cases: [(Route, bool, &[&str]); 3] = [
            (Route::Focus, false, &["restore", "focus"]),
            (Route::Token(token("abc")), true, &["restore", "activate"]),
            (
                Route::Token(token("abc")),
                false,
                &["restore", "activate", "focus"],
            ),
        ];
        for (route, sent, want) in cases {
            let window = Asked(std::cell::RefCell::default(), sent);
            perform(&window, route.clone());
            assert_eq!(window.0.into_inner(), want, "{route:?} sent={sent}");
        }
    }

    #[test]
    fn a_token_routes_by_session() {
        let cases = [
            (
                "a token on wayland is handed to the compositor",
                route(Some(token("abc")), Some(wayland())),
                Route::Token("abc".to_owned()),
            ),
            (
                "no token on wayland is a plain focus",
                route(None, Some(wayland())),
                Route::Focus,
            ),
            (
                "no token on x11 is a plain focus",
                route(None, Some(x11())),
                Route::Focus,
            ),
            (
                "an empty token is no token",
                route(Some(token("")), Some(wayland())),
                Route::Focus,
            ),
            (
                "x11 focuses through winit whatever the token",
                route(Some(token("abc")), Some(x11())),
                Route::Focus,
            ),
            (
                "a window with no display handle is focused through winit",
                route(Some(token("abc")), None),
                Route::Focus,
            ),
        ];
        for (name, got, want) in cases {
            assert_eq!(got, want, "{name}");
        }
    }
}
