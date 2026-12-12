//! Raising a window that exists, with or without an activation token. On X11, and with no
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

/// Raise `window`; with `token`, as the activation the compositor was handed it for.
pub(crate) fn raise(window: &dyn Window, token: Option<String>, host: Option<&dyn DesktopHost>) {
    let display = window.display_handle().ok().map(|handle| handle.as_raw());
    match route(token, display) {
        Route::Focus => window.focus_window(),
        Route::Token(token) => {
            let sent = host.is_some_and(|host| host.activate(window, &token).is_ok());
            if !sent {
                window.focus_window();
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
