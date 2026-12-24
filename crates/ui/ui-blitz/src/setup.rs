//! What a document is given beyond the UI kit's own contexts, shared by the window (`AppConfig`)
//! and the headless document (`HarnessConfig`), so a window, a test and a snapshot of the same
//! app see the same providers.

use crate::contexts::RootContexts;
use crate::frame_links::FrameLinks;
use crate::link_open::LinkFailureHandler;
use crate::net_policy::NetPolicy;
use crate::shell_keys::ShellKeys;
use blitz_embed::net::FileRoots;
use dioxus::prelude::VirtualDom;
use ui_components::keys::KeySource;
use ui_host_hooks::FocusFallback;

/// The app's providers for one document.
#[derive(Debug, Clone, Default)]
pub struct Setup {
    /// Values provided at the root, read with `use_context`.
    pub contexts: RootContexts,
    /// Who answers the document's requests, and its frames'.
    pub net: NetPolicy,
    /// The directories the app document may read `file:` URLs from (a wallpaper cache, an icon
    /// directory). Empty until the app names some, so an app that names none reads no file.
    pub file_roots: FileRoots,
    /// What a link clicked in a frame does.
    pub frame_links: FrameLinks,
    /// What happens when a clicked link cannot be opened in the desktop's browser or mail client.
    pub link_failed: LinkFailureHandler,
    /// Where the keyboard goes when the element that had it leaves the document.
    pub focus_fallback: FocusFallback,
    /// Where the keymap comes from, provided at the root for `Ds` to load. Our desktop's
    /// conventions until the launch names another.
    pub keys: KeySource,
    /// Who answers the keys blitz-shell has its own meaning for (its page zoom and overlays).
    pub shell_keys: ShellKeys,
}

impl Setup {
    /// Provide the keymap source and then the app's contexts at `vdom`'s root. The app's own
    /// values come last, so a `KeySource` the app provides itself wins.
    pub fn install(&self, vdom: &mut VirtualDom) {
        vdom.insert_any_root_context(Box::new(self.keys.clone()));
        self.contexts.install(vdom);
    }
}
