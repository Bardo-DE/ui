//! One window's document, built the way dioxus-native's `launch_cfg_with_props` builds it (with
//! The UI kit's features: no `net`, no hot reload), so the first window and every window
//! `open_window` adds get the same document: `Host` around the root, the app's root contexts,
//! the net, HTML-parser and navigation providers dioxus-native would give it, and Bardo faces.
//! dioxus-native adds its window contexts (the document, the window, `use_window_event`'s
//! registry, the shell, history, the renderer) when its application creates the window.

use crate::app_handle::AppHandle;
use crate::app_id::AppId;
use crate::close_request::CloseGuard;
use crate::desktop::DesktopHost;
use crate::fonts::font_context;
use crate::gpu_request::GpuRequest;
use crate::host::{Host, HostProps};
use crate::link_open::LinkOpener;
use crate::native_providers::AssetNet;
use crate::open_window::WindowHandle;
use crate::setup::Setup;
use crate::window::{Decorations, winit_icon};
use crate::window_platform::with_platform;
use crate::window_requests::{Requests, Root};
use crate::window_scroll::WindowScroll;
use crate::window_size::WindowSize;
use blitz_dom::HtmlParserProvider;
use blitz_shell::WindowConfig;
use blitz_traits::navigation::NavigationProvider;
use blitz_traits::net::NetProvider;
use dioxus::prelude::*;
use dioxus_native::winit::window::{ActivationToken, Window};
use dioxus_native::{DioxusNativeWindowRenderer, WindowAttributes};
use dioxus_native_dom::{DioxusDocument, DocumentConfig};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use ui_components::window::icon::WindowIcon;

/// What every window of the app shares: what the app gave `launch`, the request queue and the
/// app's handle.
#[derive(Clone)]
pub(crate) struct Base {
    pub(crate) setup: Setup,
    pub(crate) app_id: Option<AppId>,
    pub(crate) decorations: Decorations,
    /// The icon a window without its own shows.
    pub(crate) icon: Option<WindowIcon>,
    pub(crate) requests: Requests,
    pub(crate) handle: AppHandle,
    /// What the windows' devices are requested with.
    pub(crate) gpu: GpuRequest,
    /// The desktop's integration, when the app installed one.
    pub(crate) desktop: Option<Arc<dyn DesktopHost>>,
}

/// How one window starts.
#[derive(Clone)]
pub(crate) struct Shape {
    pub(crate) title: String,
    pub(crate) size: WindowSize,
    pub(crate) app_id: Option<AppId>,
    pub(crate) decorations: Decorations,
    pub(crate) icon: Option<WindowIcon>,
    /// The activation token this window asks the compositor to focus it with, if the process
    /// was started with one that no earlier window has taken.
    pub(crate) token: Option<ActivationToken>,
}

/// The winit window a document ended up in, filled by its `Host` on the first render (which
/// dioxus-native runs as it creates the window), so the event loop can route that window's
/// events and raise it.
#[derive(Clone, Default)]
pub(crate) struct WindowSlot(Rc<RefCell<Option<Arc<dyn Window>>>>);

impl WindowSlot {
    /// Record the window.
    pub(crate) fn fill(&self, window: Arc<dyn Window>) {
        self.0.replace(Some(window));
    }

    /// The window, once created.
    pub(crate) fn window(&self) -> Option<Arc<dyn Window>> {
        self.0.borrow().clone()
    }
}

/// What a window's components reach it through: the slot that reports its window, its scroll
/// phase, the handle that names it, and the guard asked what to do with a request to close it.
pub(crate) struct WindowParts<'a> {
    /// Reports the window once it is created.
    pub(crate) slot: &'a WindowSlot,
    /// The window's scrolling, served by the event loop after each frame.
    pub(crate) scroll: &'a WindowScroll,
    /// The window as its components name it.
    pub(crate) handle: WindowHandle,
    /// Asked first when the frame's close button or the compositor asks to close the window.
    pub(crate) close: &'a CloseGuard,
}

/// The window config for `root` shaped `shape`, drawn by `renderer`, its components reaching the
/// window through `parts`.
pub(crate) fn window_config(
    root: Root,
    shape: Shape,
    base: &Base,
    parts: WindowParts<'_>,
    renderer: DioxusNativeWindowRenderer,
) -> WindowConfig<DioxusNativeWindowRenderer> {
    let WindowParts {
        slot,
        scroll,
        handle,
        close,
    } = parts;
    let attributes = shape.size.apply(
        WindowAttributes::default()
            .with_title(shape.title)
            .with_decorations(shape.decorations.winit())
            .with_window_icon(shape.icon.and_then(|icon| winit_icon(&icon))),
    );
    let attributes = with_platform(attributes, shape.app_id.as_ref(), shape.token);
    let mut vdom = VirtualDom::new_with_props(Host, HostProps::new(root, base.setup.clone()));
    base.setup.install(&mut vdom);
    vdom.provide_root_context(base.requests.clone());
    vdom.provide_root_context(base.handle.clone());
    vdom.provide_root_context(base.handle.control());
    vdom.provide_root_context(slot.clone());
    vdom.provide_root_context(scroll.phase());
    vdom.provide_root_context(scroll.phase().after_resolve());
    vdom.provide_root_context(scroll.clone());
    vdom.provide_root_context(handle.control());
    vdom.provide_root_context(handle);
    vdom.provide_root_context(close.clone());
    let net: Arc<dyn NetProvider> = Arc::new(AssetNet);
    vdom.provide_root_context(Arc::clone(&net));
    let parser: Arc<dyn HtmlParserProvider> = Arc::new(blitz_html::HtmlProvider);
    vdom.provide_root_context(Arc::clone(&parser));
    let navigation: Arc<dyn NavigationProvider> =
        Arc::new(LinkOpener::new(base.setup.link_failed.clone()));
    let doc = DioxusDocument::new(
        vdom,
        DocumentConfig {
            net_provider: Some(net),
            html_parser_provider: Some(parser),
            navigation_provider: Some(navigation),
            font_ctx: Some(font_context()),
            ..Default::default()
        },
    );
    WindowConfig::with_attributes(Box::new(doc) as _, renderer, attributes)
        .with_builtin_keys(base.setup.shell_keys.builtin())
}
