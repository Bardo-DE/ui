//! Running a Bardo app on Blitz.
//!
//! The document, the font registration, the input modality (`ui_components::prelude::HostSignals`),
//! a `data:` net provider for mask and background images (spike S7/S8), and a redraw when a timer
//! or an image lands.
//!
//! The window is blitz's portable `dioxus-native` shell (winit), so an app runs the same on any
//! OS; `crate::host` wraps the app to supply what Bardo needs on top of it. ui-blitz runs the
//! event loop itself (`crate::window_shell`), one dioxus-native application per window, so the
//! app can open more windows (`crate::open_window`).

mod runtime;

use crate::error::LaunchError;
pub use runtime::{RuntimeGuard, enter_runtime};

use crate::app_handle::AppHandle;
use crate::app_id::AppId;
use crate::app_life::{LastWindowClosed, Lifecycle};
use crate::contexts::RootContexts;
use crate::desktop::DesktopHost;
use crate::frame_links::FrameLinks;
use crate::gpu_request::GpuRequest;
use crate::keymap_choice::KeymapChoice;
use crate::link_open::LinkFailureHandler;
use crate::net_policy::NetPolicy;
use crate::open_window::WindowSpec;
use crate::setup::Setup;
use crate::shell_keys::ShellKeys;
use crate::startup_token::LaunchTokens;
use crate::window::Decorations;
use crate::window_build::Base;
use crate::window_requests::{Requests, Root};
use crate::window_shell::Windows;
use crate::window_size::WindowSize;
use blitz_embed::net::FileRoots;
use dioxus::prelude::*;
use keymap::{KeymapSource, Overrides, Platform};
use std::sync::Arc;
use std::time::Instant;
use tokio::runtime::Handle;
use ui_components::window::icon::WindowIcon;
use ui_host_hooks::FocusFallback;

/// How the window starts, and what its document is given: build it with [`AppConfig::new`] and
/// the `with_*` methods.
#[derive(Debug, Clone)]
pub struct AppConfig {
    /// The first window: its title and size, and the application id and decorations every
    /// later window falls back to.
    first: WindowSpec,
    /// What the document is given beyond the UI kit's own contexts.
    setup: Setup,
    /// What the app does when its last window closes.
    last_window: LastWindowClosed,
    /// The handle the app's own threads reach the loop through.
    handle: AppHandle,
    /// The wgpu features and limits the windows' device is created with.
    gpu: GpuRequest,
    /// The runtime the app's tasks run on; `None` is one `launch` builds and owns.
    runtime: Option<Handle>,
    /// Where the keymap comes from; the environment's own unless the app names a source.
    keymap: KeymapChoice,
    /// The app's own keymap changes, laid over whatever source the keymap comes from.
    keymap_overrides: Option<Overrides>,
    /// The desktop's integration; none is the plain winit path.
    desktop: Option<Arc<dyn DesktopHost>>,
}

impl AppConfig {
    /// A first window of `size` titled `title`, with no app contexts.
    pub fn new(title: impl Into<String>, size: WindowSize) -> Self {
        AppConfig {
            first: WindowSpec::new(title, size),
            setup: Setup::default(),
            last_window: LastWindowClosed::default(),
            handle: AppHandle::new(),
            gpu: GpuRequest::default(),
            runtime: None,
            keymap: KeymapChoice::default(),
            keymap_overrides: None,
            desktop: None,
        }
    }

    /// Install the desktop's integration: activation tokens, the window frame and the desktop's
    /// own keymap source (see [`DesktopHost`]). Without one the windows are raised through winit,
    /// the compositor is told nothing about their frames, and the keymap is the platform's
    /// conventions.
    #[must_use]
    pub fn with_desktop(mut self, host: Arc<dyn DesktopHost>) -> Self {
        self.desktop = Some(host);
        self
    }

    /// What the app does when its last window closes (default [`LastWindowClosed::Exit`]).
    /// Windows are independent: closing any of them, the first included, closes only that one.
    #[must_use]
    pub fn with_last_window(mut self, policy: LastWindowClosed) -> Self {
        self.last_window = policy;
        self
    }

    /// Bind `handle` to this app's event loop, so threads that hold a clone can open windows,
    /// redraw them or end the app (default: a handle of the app's own, reached from a window
    /// with [`use_app_handle`](crate::use_app_handle)).
    #[must_use]
    pub fn with_handle(mut self, handle: AppHandle) -> Self {
        self.handle = handle;
        self
    }

    /// The wgpu features and limits every window's device is requested with (default: the
    /// renderer's own, no extra features). A GPU that lacks one cannot make the device, so ask
    /// only for what the app cannot do without.
    #[must_use]
    pub fn with_gpu(mut self, gpu: GpuRequest) -> Self {
        self.gpu = gpu;
        self
    }

    /// Run the app's `tokio::spawn` calls on the runtime `handle` belongs to, the caller's own
    /// (default: `launch` builds a runtime of two worker threads and drops it when the loop ends).
    /// `launch` enters it on the calling thread for the whole run.
    #[must_use]
    pub fn with_runtime(mut self, handle: Handle) -> Self {
        self.runtime = Some(handle);
        self
    }

    /// Where the app's keymap comes from, loaded for the platform the environment names
    /// (default: the desktop host's source if one is installed, else the platform's
    /// conventions). A launcher with a key remap of its own passes the remap's source here. The source is called from any thread when its settings change
    /// (`KeymapSource::watch`), so it is `Send + Sync`.
    #[must_use]
    pub fn with_keymap_source(mut self, source: Box<dyn KeymapSource + Send + Sync>) -> Self {
        self.keymap = KeymapChoice::Given(Arc::from(source));
        self
    }

    /// [`with_keymap_source`](AppConfig::with_keymap_source) for a platform the app names itself
    /// instead of the one detected.
    #[must_use]
    pub fn with_keymap(
        mut self,
        platform: Platform,
        source: Box<dyn KeymapSource + Send + Sync>,
    ) -> Self {
        self.keymap = KeymapChoice::GivenFor(platform, Arc::from(source));
        self
    }

    /// The app's own keymap changes (an app with its own rebinding file reads it into the chord keymap
    /// `Overrides`), laid on top of the keymap source, detected or given, so the shared keymap
    /// holds them and the detection stays. Kept across a reload; those it cannot apply are in
    /// `Keys::problems`. A second call replaces the first.
    #[must_use]
    pub fn with_keymap_overrides(mut self, overrides: Overrides) -> Self {
        self.keymap_overrides = Some(overrides);
        self
    }

    /// The GPU request windows are opened with.
    #[must_use]
    pub fn gpu(&self) -> &GpuRequest {
        &self.gpu
    }

    /// The window's desktop application id (the Wayland `app_id`, the X11 `WM_CLASS`), so the
    /// desktop matches it to the app's `.desktop` file for its icon and name.
    #[must_use]
    pub fn with_app_id(mut self, id: AppId) -> Self {
        self.first = self.first.with_app_id(id);
        self
    }

    /// The icon every window shows, where the platform takes one from the window (X11 and Windows;
    /// winit has no window icon on macOS, where the bundle gives the dock icon). Wayland takes the icon from the app's `.desktop` file, matched by
    /// [`with_app_id`](AppConfig::with_app_id), so set that too. A window opened with its own
    /// [`WindowSpec::with_icon`] shows that one. The running window's icon changes with
    /// `ui_components::prelude::WindowHost::set_icon`.
    #[must_use]
    pub fn with_icon(mut self, icon: WindowIcon) -> Self {
        self.first = self.first.with_icon(icon);
        self
    }

    /// Who draws the window's frame (default [`Decorations::Server`]). An app whose root draws
    /// `ui_components::prelude::WindowFrame::Titlebar` passes [`Decorations::Client`], so the window has no second
    /// frame around it.
    #[must_use]
    pub fn with_decorations(mut self, decorations: Decorations) -> Self {
        self.first = self.first.with_decorations(decorations);
        self
    }

    /// Provide `value` at the root, read with `use_context::<T>()` anywhere in the app: the
    /// window's equivalent of dioxus desktop's `LaunchBuilder::with_context`.
    #[must_use]
    pub fn with_context<T: Clone + Send + Sync + 'static>(mut self, value: T) -> Self {
        self.setup.contexts = self.setup.contexts.with(value);
        self
    }

    /// Who answers the document's requests beyond `data:`, and its frames' (default
    /// [`NetPolicy::Local`]).
    #[must_use]
    pub fn with_net(mut self, policy: NetPolicy) -> Self {
        self.setup.net = policy;
        self
    }

    /// The directories the app document may read `file:` URLs from (default none). The app names
    /// every place it shows local files from (a wallpaper cache, an icon directory); a `file:`
    /// request anywhere else, one that only reaches a root through a symlink or `..`, and one for
    /// anything but a regular file of at most 32 MiB is refused. An app that sets no roots reads
    /// no `file:` URLs at all; `data:` is not affected, and a frame is never served `file:`.
    #[must_use]
    pub fn with_file_roots(mut self, roots: FileRoots) -> Self {
        self.setup.file_roots = roots;
        self
    }

    /// What a link clicked inside a frame does (default [`FrameLinks::default`]): a frame never
    /// navigates, so the app opens the link itself or nothing happens.
    #[must_use]
    pub fn with_frame_links(mut self, links: FrameLinks) -> Self {
        self.setup.frame_links = links;
        self
    }

    /// What happens when a clicked `http`, `https` or `mailto` link cannot be opened (default: a
    /// line on stderr). The handler runs on a worker thread, not the UI thread.
    #[must_use]
    pub fn with_link_failure(mut self, handler: LinkFailureHandler) -> Self {
        self.setup.link_failed = handler;
        self
    }

    /// Where the keyboard goes after a click on nothing focusable (default
    /// [`FocusFallback::Ancestor`]: the nearest focusable ancestor, as in a browser).
    #[must_use]
    pub fn with_focus_fallback(mut self, fallback: FocusFallback) -> Self {
        self.setup.focus_fallback = fallback;
        self
    }

    /// Who answers the keys blitz-shell has its own meaning for (default [`ShellKeys::Blitz`]):
    /// with [`ShellKeys::App`] every key is the document's, and the app zooms the page through
    /// `WindowHost::page_zoom`.
    #[must_use]
    pub fn with_shell_keys(mut self, keys: ShellKeys) -> Self {
        self.setup.shell_keys = keys;
        self
    }

    /// Provide every value in `contexts` at the root, after any already given.
    #[must_use]
    pub fn with_contexts(mut self, contexts: RootContexts) -> Self {
        self.setup.contexts = self.setup.contexts.and(contexts);
        self
    }
}

/// `keys` with the app's own changes on top, when it has any.
fn layered(
    keys: ui_components::keys::KeySource,
    overrides: Option<Overrides>,
) -> ui_components::keys::KeySource {
    match overrides {
        Some(overrides) => keys.with_overrides(overrides),
        None => keys,
    }
}

/// Run `app` in a first window until the app's [`LastWindowClosed`] policy ends the loop (by
/// default, when the last window closes).
///
/// Windows it opens with [`crate::open_window`] or an [`AppHandle`] are independent of the first:
/// closing any one closes only it.
///
/// # Errors
///
/// Returns `LaunchError::Runtime` when no tokio runtime can be started, and
/// `LaunchError::EventLoop` when the windowing event loop cannot run.
pub fn launch(app: fn() -> Element, config: AppConfig) -> Result<(), LaunchError> {
    run(Some(app), config)
}

/// Run the event loop with no window.
///
/// The app opens its windows through the [`AppHandle`] given to [`AppConfig::with_handle`] (the
/// title and size of the `config` are not used; its application id, decorations and contexts are
/// every window's defaults). It returns when the app's policy or `AppHandle::quit` ends the loop;
/// with [`LastWindowClosed::StayFor`] the loop's linger counts from the start.
///
/// # Errors
///
/// Returns `LaunchError::Runtime` when no tokio runtime can be started, and
/// `LaunchError::EventLoop` when the windowing event loop cannot run.
pub fn launch_idle(config: AppConfig) -> Result<(), LaunchError> {
    run(None, config)
}

fn run(first: Option<fn() -> Element>, config: AppConfig) -> Result<(), LaunchError> {
    // First, before the runtime below or the event loop start a thread: clearing the activation
    // token from the environment while another thread may read it is undefined behaviour.
    let tokens = LaunchTokens::from_env();
    // Held until this call returns, which does not happen until the loop ends — i.e., for
    // the process's life. See `runtime` for why a host thread must enter Tokio at all.
    let (owned, given) = if let Some(handle) = config.runtime.clone() {
        (None, handle)
    } else {
        let runtime = runtime::build()?;
        let handle = runtime.handle().clone();
        (Some(runtime), handle)
    };
    let entered = given.enter();
    let event_loop = blitz_shell::create_default_event_loop();
    let waker = event_loop.create_proxy();
    config.handle.bind({
        let waker = event_loop.create_proxy();
        move || waker.wake_up()
    });
    // The one read of the environment for the keymap: the platform and, for it, the settings file.
    let setup = Setup {
        keys: layered(
            config
                .keymap
                .resolve(&|name| std::env::var(name).ok(), config.desktop.as_deref()),
            config.keymap_overrides,
        ),
        ..config.setup
    };
    let base = Base {
        setup,
        app_id: config.first.app_id_or(None),
        icon: config.first.icon_or(None),
        decorations: config.first.decorations_or(Decorations::Server),
        requests: Requests::new(move || waker.wake_up()),
        handle: config.handle.clone(),
        gpu: config.gpu.clone(),
        desktop: config.desktop.clone(),
    };
    if let Some(app) = first {
        base.requests.open(config.first, Root::Plain(app));
    }
    let windows = Windows::new(
        base,
        Lifecycle::new(config.last_window, Instant::now()),
        tokens,
    );
    // An event loop that cannot run leaves the app no window to show anything in.
    let ran = event_loop.run_app(windows);
    config.handle.end();
    // Entered runtime first, then the owned one (dropping a runtime inside its own entry panics).
    drop(entered);
    drop(owned);
    ran.map_err(|error| LaunchError::EventLoop(Box::new(error)))
}
