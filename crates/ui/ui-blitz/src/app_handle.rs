//! A handle to the running app that any thread may hold: open a window, redraw the windows, end
//! the app. `open_window` needs a component's context, so an app whose requests arrive elsewhere
//! (a D-Bus service on a tokio task, a timer, a file watcher) cannot use it; the [`AppHandle`] is
//! the way in from outside. Make one before `launch`, give a clone to the app's own threads and
//! the other to [`AppConfig::with_handle`](crate::AppConfig::with_handle); `launch` binds it to
//! its event loop. A request made before the loop runs waits for it; one made after it ended is
//! refused with [`AppEndedError`].
//!
//! Every window's root can also read its app's handle with [`use_app_handle`].

use crate::open_window::WindowSpec;
use crate::outputs::Outputs;
use crate::screen_area::ScreenArea;
use crate::window_requests::Root;
use crate::window_size::Extent;
use dioxus::prelude::*;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use ui_host_hooks::{AppControl, AppEndedError};

/// What a thread asked of the loop. The root is built on the loop's thread (a `Root` holds an
/// `Rc`), from a closure that carries only `Send` data.
pub(crate) enum Remote {
    Open {
        spec: WindowSpec,
        make: Box<dyn FnOnce() -> Root + Send>,
    },
    Redraw,
    /// The shell's outputs changed: the screen is read again.
    Screen,
    /// The windows are asked first, and one that declines keeps the app running.
    AskToQuit,
    Quit,
    Hold,
    Release,
}

type Wake = Arc<dyn Fn() + Send + Sync>;

/// Where the handle stands with the event loop.
#[derive(Default)]
enum Binding {
    /// No loop yet: requests wait.
    #[default]
    Unbound,
    /// `launch` bound the handle to a loop; the waker wakes it.
    Bound(Wake),
    /// The loop ended: requests are refused.
    Ended,
}

#[derive(Default)]
struct State {
    pending: VecDeque<Remote>,
    binding: Binding,
    /// The screen new windows open on, set by the loop once it can read monitors.
    screen: Option<ScreenArea>,
    /// What the shell reported of its outputs; empty without it.
    desktop: Outputs,
}

/// A handle to the running app, cloneable and `Send + Sync`: see the module documentation.
#[derive(Clone, Default)]
pub struct AppHandle(Arc<Mutex<State>>);

impl std::fmt::Debug for AppHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppHandle").finish_non_exhaustive()
    }
}

impl AppHandle {
    /// What a window's root may ask of the app, as `ui_host_hooks::use_app_control` reads it.
    #[must_use]
    pub fn control(&self) -> AppControl {
        let handle = self.clone();
        AppControl::new(move || handle.quit())
    }

    /// A handle bound to no app yet. Hand it to `AppConfig::with_handle`.
    #[must_use]
    pub fn new() -> Self {
        AppHandle::default()
    }

    /// Open a window of this app rendering `root`, as `open_window` does from a component. The
    /// window opens the next time the event loop runs, which this wakes. It returns once the
    /// request is queued, with no handle to the window: close it from its own frame or from
    /// inside its document.
    ///
    /// # Errors
    ///
    /// Returns `AppEndedError` when the app's event loop has ended.
    pub fn open_window(
        &self,
        spec: WindowSpec,
        root: fn() -> Element,
    ) -> Result<(), AppEndedError> {
        self.push(Remote::Open {
            spec,
            make: Box::new(move || Root::Plain(root)),
        })
    }

    /// Open a window rendering `root` with `props`, as `open_window_with` does. The props cross
    /// threads, so they are `Send`; `root` builds from them on the event loop's thread.
    ///
    /// # Errors
    ///
    /// Returns `AppEndedError` when the app's event loop has ended.
    pub fn open_window_with<P: Clone + Send + 'static>(
        &self,
        spec: WindowSpec,
        root: fn(P) -> Element,
        props: P,
    ) -> Result<(), AppEndedError> {
        self.push(Remote::Open {
            spec,
            make: Box::new(move || Root::Shared(Rc::new(move || root(props.clone())))),
        })
    }

    /// Ask every window to repaint, and wake the event loop: the proxy a worker thread uses to
    /// have the UI thread look again.
    ///
    /// # Errors
    ///
    /// Returns `AppEndedError` when the app's event loop has ended.
    pub fn redraw(&self) -> Result<(), AppEndedError> {
        self.push(Remote::Redraw)
    }

    /// Tell the app what the shell reports of its outputs, and wake the loop to read the screen again. From then on
    /// [`screen_area`](AppHandle::screen_area) answers with the shell's work area and scale
    /// where it matches the monitor (`WorkBasis::Desktop`); empty outputs return it to the
    /// window system's own size.
    ///
    /// # Errors
    ///
    /// Returns `AppEndedError` when the app's event loop has ended.
    pub fn set_desktop_outputs(&self, outputs: Outputs) -> Result<(), AppEndedError> {
        self.lock().desktop = outputs;
        self.push(Remote::Screen)
    }

    /// End the app as the person would: each window is asked as if they closed it
    /// ([`use_close_request`](crate::use_close_request)), and the app ends as [`quit`](Self::quit)
    /// ends it once all agree. The first that declines is brought to the front, where it asks
    /// about its unsaved work; the app goes on, and is asked to quit again once that is settled.
    ///
    /// # Errors
    ///
    /// Returns `AppEndedError` when the app's event loop has ended.
    pub fn ask_to_quit(&self) -> Result<(), AppEndedError> {
        self.push(Remote::AskToQuit)
    }

    /// End the app: every window is dropped and `launch` returns, whatever the
    /// `LastWindowClosed` policy says, and no window is asked ([`ask_to_quit`](Self::ask_to_quit)
    /// asks them).
    ///
    /// # Errors
    ///
    /// Returns `AppEndedError` when the app's event loop has ended.
    pub fn quit(&self) -> Result<(), AppEndedError> {
        self.push(Remote::Quit)
    }

    /// Keep the event loop running with no window open, until the returned hold is dropped: a
    /// program that plays with no window holds the loop while it does. The `LastWindowClosed`
    /// policy applies again once the last hold is gone and no window is open (its linger starts
    /// then). It fails once the app has ended.
    ///
    /// # Errors
    ///
    /// Returns `AppEndedError` once the app has ended.
    pub fn hold(&self) -> Result<AppHold, AppEndedError> {
        self.push(Remote::Hold)?;
        Ok(AppHold(self.clone()))
    }

    /// The logical-pixel extent of the monitor the next window opens on (the primary monitor, or
    /// the first listed), for sizing a window before it opens: `Extent::fit` and
    /// `WindowSize::fitting` cap a natural size to it. `None` until the event loop is running
    /// (the first window's own size is therefore fixed before it is known) and where winit lists
    /// no monitor. It is the monitor's whole size ([`ScreenArea::output`]): winit has no
    /// work-area query, so panels and docks (Wayland exclusive zones) are not subtracted.
    /// [`screen_area`](AppHandle::screen_area) says the same with the scale and what is known.
    #[must_use]
    pub fn screen_extent(&self) -> Option<Extent> {
        self.screen_area().map(|area| area.output)
    }

    /// The monitor the next window opens on, with its work area and scale (see [`ScreenArea`] for
    /// what a client can and cannot know of it). `None` where [`screen_extent`](AppHandle::screen_extent)
    /// is.
    #[must_use]
    pub fn screen_area(&self) -> Option<ScreenArea> {
        self.lock().screen
    }

    /// Whether the event loop has ended.
    #[must_use]
    pub fn has_ended(&self) -> bool {
        matches!(self.lock().binding, Binding::Ended)
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn push(&self, request: Remote) -> Result<(), AppEndedError> {
        let wake = {
            let mut state = self.lock();
            let wake = match &state.binding {
                Binding::Ended => return Err(AppEndedError),
                Binding::Unbound => None,
                Binding::Bound(wake) => Some(Arc::clone(wake)),
            };
            state.pending.push_back(request);
            wake
        };
        if let Some(wake) = wake {
            wake();
        }
        Ok(())
    }

    /// Bind the handle to the loop `wake` wakes, waking it once if requests are already waiting.
    pub(crate) fn bind(&self, wake: impl Fn() + Send + Sync + 'static) {
        let wake: Wake = Arc::new(wake);
        let waiting = {
            let mut state = self.lock();
            if !matches!(state.binding, Binding::Ended) {
                state.binding = Binding::Bound(Arc::clone(&wake));
            }
            !state.pending.is_empty()
        };
        if waiting {
            wake();
        }
    }

    /// What the shell last reported of its outputs.
    pub(crate) fn desktop_outputs(&self) -> Outputs {
        self.lock().desktop.clone()
    }

    /// The loop read the screen.
    pub(crate) fn set_screen(&self, screen: Option<ScreenArea>) {
        self.lock().screen = screen;
    }

    /// Every request since the last take, oldest first.
    pub(crate) fn take(&self) -> Vec<Remote> {
        self.lock().pending.drain(..).collect()
    }

    /// The loop ended: refuse what comes, drop what waits.
    pub(crate) fn end(&self) {
        let mut state = self.lock();
        state.binding = Binding::Ended;
        state.pending.clear();
    }
}

/// A claim on the event loop staying alive, made by [`AppHandle::hold`]; dropping it lets go.
#[derive(Debug)]
pub struct AppHold(AppHandle);

impl Drop for AppHold {
    fn drop(&mut self) {
        // A loop that has ended has nothing left to hold.
        let _ended = self.0.push(Remote::Release);
    }
}

/// The app's handle, from inside any window's document: `None` where there is no app (the
/// harness, a snapshot).
pub fn use_app_handle() -> Option<AppHandle> {
    use_hook(try_consume_context::<AppHandle>)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::window_size::WindowSize;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn empty() -> Element {
        rsx! {}
    }

    fn counting(handle: &AppHandle) -> Arc<AtomicUsize> {
        let woken = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&woken);
        handle.bind(move || {
            seen.fetch_add(1, Ordering::SeqCst);
        });
        woken
    }

    fn spec() -> WindowSpec {
        WindowSpec::new("T", WindowSize::new(10, 10))
    }

    #[test]
    fn a_request_before_the_loop_binds_waits_and_wakes_it_at_the_bind() {
        let handle = AppHandle::new();
        handle.open_window(spec(), empty).unwrap();
        let woken = counting(&handle);
        assert_eq!(woken.load(Ordering::SeqCst), 1);
        assert_eq!(handle.take().len(), 1);
    }

    #[test]
    fn a_bound_handle_wakes_the_loop_for_each_request_from_any_thread() {
        let handle = AppHandle::new();
        let woken = counting(&handle);
        assert_eq!(
            woken.load(Ordering::SeqCst),
            0,
            "nothing waiting at the bind"
        );
        let other = handle.clone();
        std::thread::spawn(move || {
            other.open_window_with(spec(), |_: u32| rsx! {}, 7).unwrap();
            other.redraw().unwrap();
            other.ask_to_quit().unwrap();
            other.quit().unwrap();
        })
        .join()
        .expect("the worker thread ends cleanly");
        assert_eq!(woken.load(Ordering::SeqCst), 4);
        let kinds: Vec<&str> = handle
            .take()
            .iter()
            .map(|request| match request {
                Remote::Open { .. } => "open",
                Remote::Redraw => "redraw",
                Remote::Screen => "screen",
                Remote::AskToQuit => "ask to quit",
                Remote::Quit => "quit",
                Remote::Hold => "hold",
                Remote::Release => "release",
            })
            .collect();
        assert_eq!(kinds, ["open", "redraw", "ask to quit", "quit"]);
        assert!(handle.take().is_empty());
    }

    #[test]
    fn a_request_after_the_loop_ended_is_refused() {
        let handle = AppHandle::new();
        let woken = counting(&handle);
        assert!(!handle.has_ended());
        handle.end();
        assert!(handle.has_ended());
        assert_eq!(handle.open_window(spec(), empty), Err(AppEndedError));
        assert_eq!(handle.quit(), Err(AppEndedError));
        assert_eq!(handle.redraw(), Err(AppEndedError));
        assert_eq!(woken.load(Ordering::SeqCst), 0);
        assert!(handle.take().is_empty());
    }

    #[test]
    fn the_root_a_remote_open_carries_is_built_where_it_is_taken() {
        let handle = AppHandle::new();
        handle
            .open_window_with(spec(), |_: String| rsx! {}, "x".to_owned())
            .unwrap();
        let built = handle.take().into_iter().find_map(|request| match request {
            Remote::Open { make, .. } => Some(make()),
            Remote::Redraw
            | Remote::Screen
            | Remote::AskToQuit
            | Remote::Quit
            | Remote::Hold
            | Remote::Release => None,
        });
        assert!(matches!(built, Some(Root::Shared(_))));
    }

    #[test]
    fn a_hold_is_a_request_and_its_drop_is_another() {
        let handle = AppHandle::new();
        let _woken = counting(&handle);
        let hold = handle.hold().expect("the loop has not ended");
        drop(hold);
        let kinds: Vec<&str> = handle
            .take()
            .iter()
            .map(|request| match request {
                Remote::Hold => "hold",
                Remote::Release => "release",
                Remote::Open { .. }
                | Remote::Redraw
                | Remote::Screen
                | Remote::AskToQuit
                | Remote::Quit => "other",
            })
            .collect();
        assert_eq!(kinds, ["hold", "release"]);
    }

    #[test]
    fn a_hold_after_the_loop_ended_is_refused_and_dropping_one_is_harmless() {
        let handle = AppHandle::new();
        let _woken = counting(&handle);
        let hold = handle.hold().expect("not ended yet");
        handle.end();
        drop(hold);
        handle.hold().unwrap_err();
    }

    #[test]
    fn the_shells_outputs_are_kept_and_wake_the_loop() {
        let handle = AppHandle::new();
        let woken = counting(&handle);
        assert!(handle.desktop_outputs().areas().is_empty());
        let shell = Outputs::new(vec![crate::outputs::OutputArea::default()]);
        handle
            .set_desktop_outputs(shell.clone())
            .expect("not ended yet");
        assert_eq!(handle.desktop_outputs(), shell);
        assert_eq!(woken.load(std::sync::atomic::Ordering::SeqCst), 1);
        handle.end();
        assert!(handle.set_desktop_outputs(Outputs::default()).is_err());
    }
}
