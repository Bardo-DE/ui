//! Spaces for an app: tinted contexts an app shares with the desktop (design/21-SPACES.md section
//! 13). The model is `ui_style::space::list`; this crate is what sits between it and the screen:
//! the controller hooks ([`spaces::use_spaces`], [`spaces::use_today`]), the switch chord and the
//! Switch-to-Space keys ([`space_switch`]), the sidebar head and foot, the Space's menu and its Edit
//! Space sheet, the Today section and its tabs ([`today_tabs`]), and the Space editor
//! ([`space_editor`]) with the Space dots.
//!
//! It is its own crate because only an app with Spaces needs it: the core kit, `ui-components`, names
//! none of it. The crate adds its two sheets to the design system's: an app lists [`KIT`] among its
//! kits (`kits()`) and draws with `stylesheet()`, the way it adds `ui_shell`'s.

pub(crate) mod kit;
pub(crate) mod sheets;
pub mod space_editor;
pub mod space_switch;
pub mod spaces;
pub mod today_tabs;

pub mod prelude;

// The curated roots: the stylesheet assembly. Every other name is in `prelude` or at its home path.
pub use crate::kit::{KIT, component_sheets, kits, stylesheet};
