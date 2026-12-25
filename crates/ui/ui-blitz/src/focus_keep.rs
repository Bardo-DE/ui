//! The keyboard after the element that had it leaves the document.
//!
//! Blitz resets the focus to nowhere when the focused node is removed
//! (`clear_interaction_state_for_removed_node`), so a menu that closed on Escape, or a field
//! whose own Enter removed it, left every later key going to the document's root instead of
//! the app's `.app[tabindex]`. Under `FocusFallback::Ancestor` the host looks at the focus after
//! each settled frame (the harness) or window event (the window, before the document hears the
//! event), and when the element it last saw focused is gone and the focus is nowhere, focuses
//! the nearest focusable ancestor that element had, remembered while it was there (Blitz severs
//! a removed node from its parent). A surface a component registered through `ui_components::host::hand_back::HandBack`
//! (a floating menu's panel, whose own ancestors are the overlay layer) gives it to the element
//! it named first (the menu's anchor). After those, the element focused before the removed one
//! and then the element under the pointer when the keyboard moved to it from outside its surface (the button whose press
//! opened the menu, when the menu's own focus overtook the press's): the opener, in both cases.
//!
//! An app may name one element `data-focus-home` (focusable, say its main list): it takes the
//! keyboard where only a container around it, such as the window's root, would be left.
//!
//! A focus cleared on purpose (a field's blur, a click on nothing) leaves the element in the
//! document, and the keeper then does nothing, even if the element leaves later. Unless the
//! element stands in a floating surface: a press outside it clears the focus and closes it, so
//! once it leaves, the keyboard goes back as if the surface had still held it.

use crate::focus_chain::{Candidates, Mark, layer_of, same_surface};
use crate::node_ref::{DocRef, NodeRef};
use blitz_dom::{BaseDocument, NodeId};
use dioxus::prelude::MountedData;
use std::cell::RefCell;
use std::rc::Rc;

/// The element last seen with the keyboard, and where the keyboard could go without it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Held {
    node: Mark,
    /// The element itself (if focusable) and its focusable ancestors, nearest first.
    candidates: Candidates,
}

impl Held {
    /// The keyboard on the element `id`, if it is one.
    fn by(doc: &BaseDocument, id: NodeId) -> Option<Held> {
        Some(Held {
            node: Mark::of(doc.get_node(id)?)?,
            candidates: Candidates::from(doc, id),
        })
    }
}

/// What the keeper last saw.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
enum Seen {
    /// Nothing focused yet, or the keeper just moved the focus.
    #[default]
    Nothing,
    /// An element has the keyboard.
    On(Held),
    /// The focus was cleared while the element stayed: on purpose, so it is left there, unless
    /// the element is `floating` (in an overlay) and leaves.
    Released { held: Held, floating: bool },
}

impl Seen {
    fn held(&self) -> Option<&Held> {
        match self {
            Seen::Nothing => None,
            Seen::On(held) | Seen::Released { held, .. } => Some(held),
        }
    }
}

/// The host's memory of the focus, one per document.
#[derive(Debug, Clone, Default)]
pub struct FocusKeeper {
    seen: Seen,
    /// The candidates of the element focused before the last one, then those under the pointer
    /// when the focus moved.
    before: Candidates,
    /// Surfaces that give the keyboard back to a named element (`ui_components::host::hand_back::HandBack`).
    returns: Vec<HandBack>,
}

/// One registered hand-back: when `surface` is removed with the keyboard, `opener` has it next;
/// if the opener has gone too (the pick swapped the view it stood in), `fallback` does, the
/// opener's focusable ancestors as they were when the surface mounted.
#[derive(Debug, Clone, PartialEq, Eq)]
struct HandBack {
    surface: NodeId,
    opener: NodeId,
    fallback: Candidates,
}

impl FocusKeeper {
    /// Look at `doc`'s focus: remember a newly focused element, and answer the element to focus
    /// when the one that had the keyboard was removed.
    pub(crate) fn look(&mut self, doc: &BaseDocument) -> Option<NodeId> {
        match focused(doc) {
            Some(held) => {
                if self.seen.held().map(|seen| &seen.node) != Some(&held.node) {
                    self.before = self.before_next(doc, held.node.node());
                }
                self.seen = Seen::On(held);
                None
            }
            None => self.lost(doc),
        }
    }

    /// The candidates to fall back on once the element now focused is removed: those of the
    /// element that had the keyboard, then the one under the pointer, then what was to be
    /// returned to before that. So a keyboard that moved about inside a sheet or a popover still
    /// finds what had it before the surface opened. When the element that had it is already gone
    /// (a menu replaced by the part its row opened), it was only passing the keyboard on, so the
    /// history stands as it was. A move from one element of a surface to another (Tab in a
    /// sheet) was not made by the pointer, so what rests under it is not remembered.
    fn before_next(&self, doc: &BaseDocument, next: NodeId) -> Candidates {
        let newer = match self.seen.held() {
            Some(seen) if seen.node.is_here(doc) => {
                if same_surface(doc, seen.node.node(), next) {
                    seen.candidates.clone()
                } else {
                    seen.candidates.then(&under_pointer(doc))
                }
            }
            Some(_) => return self.before.clone(),
            None => under_pointer(doc),
        };
        newer.then(&self.before).live_once(doc)
    }

    /// Record that `surface`, removed with the keyboard, gives it to `opener`, or to `fallback`
    /// (the opener's focusable ancestors, read now) once the opener is gone.
    pub(crate) fn hand_back(&mut self, surface: NodeId, opener: NodeId, fallback: Candidates) {
        self.returns.retain(|back| back.surface != surface);
        self.returns.push(HandBack {
            surface,
            opener,
            fallback,
        });
    }

    /// What the opener of the nearest registered surface that left `doc` with `held` offers now
    /// (its ancestors from when the surface mounted, if the opener has gone too): the surface had
    /// the keyboard itself, or something inside it did. The registrations of surfaces no longer in
    /// `doc` are forgotten.
    fn opener_of(&mut self, doc: &BaseDocument, held: &Held) -> Candidates {
        let offered = std::iter::once(held.node.node())
            .chain(held.candidates.nodes())
            .filter(|&surface| !in_document(doc, surface))
            .find_map(|surface| self.returns.iter().find(|back| back.surface == surface))
            .map(|back| {
                if in_document(doc, back.opener) {
                    Candidates::from(doc, back.opener)
                } else {
                    back.fallback.clone()
                }
            });
        self.returns.retain(|back| in_document(doc, back.surface));
        offered.unwrap_or_default()
    }

    /// The focus is nowhere: removed, or cleared on purpose.
    fn lost(&mut self, doc: &BaseDocument) -> Option<NodeId> {
        let held = match self.seen.clone() {
            Seen::On(held) if held.node.is_here(doc) => {
                let floating = layer_of(doc, held.node.node()).is_some();
                self.seen = Seen::Released { held, floating };
                return None;
            }
            Seen::On(held) => held,
            Seen::Released {
                held,
                floating: true,
            } if !held.node.is_here(doc) => held,
            Seen::Nothing | Seen::Released { .. } => return None,
        };
        let next = self
            .opener_of(doc, &held)
            .then(&held.candidates)
            .then(&self.before)
            .first_live(doc)
            .map(|next| named_home(doc, next).unwrap_or(next));
        // What takes it is held from now on, not from the next look: it may be drawn anew before.
        self.seen = next
            .and_then(|next| Held::by(doc, next))
            .map_or(Seen::Nothing, Seen::On);
        next
    }
}

/// The element the app names as the keyboard's home (`data-focus-home`), when `next` is only a
/// container around it (the window's own root): what had the keyboard has gone, and the root is
/// no place to leave it.
fn named_home(doc: &BaseDocument, next: NodeId) -> Option<NodeId> {
    if doc
        .get_node(next)
        .is_none_or(blitz_dom::Node::is_focussable)
    {
        return None;
    }
    let home = doc.query_selector("[*|data-focus-home]").ok().flatten()?;
    let inside = std::iter::successors(doc.get_node(home)?.parent, |&id| {
        doc.get_node(id).and_then(|node| node.parent)
    })
    .any(|id| id == next);
    let takes = Candidates::from(doc, home).nodes().next() == Some(home);
    (inside && takes).then_some(home)
}

/// Whether the keyboard is nowhere: no focused node, or the root element.
fn nowhere(doc: &BaseDocument) -> bool {
    let root = doc.try_root_element().map(|root| root.id);
    doc.get_focussed_node_id()
        .is_none_or(|focused| Some(focused) == root)
}

/// The focusable elements from the one under the pointer up.
fn under_pointer(doc: &BaseDocument) -> Candidates {
    doc.get_hover_node_id()
        .map_or_else(Candidates::default, |node| Candidates::from(doc, node))
}

/// Whether `node` is in `doc`'s tree.
fn in_document(doc: &BaseDocument, node: NodeId) -> bool {
    doc.get_node(node)
        .is_some_and(|found| found.flags.is_in_document())
}

/// The element with the keyboard, unless it is nowhere.
fn focused(doc: &BaseDocument) -> Option<Held> {
    if nowhere(doc) {
        return None;
    }
    Held::by(doc, doc.get_focussed_node_id()?)
}

/// Look at the document behind `doc` and focus what the keeper answers. `true` when it focused
/// an ancestor of a removed element. A document the renderer holds is looked at next time.
pub fn keep(keeper: &mut FocusKeeper, doc: &DocRef) -> bool {
    let before = keeper.clone();
    let Some(Some(next)) = doc.read(|read| keeper.look(read)) else {
        return false;
    };
    if let Ok(()) = doc.write(|write| {
        write.set_focus_to(next);
        crate::focus::caret_after_text(write, next);
        write.shell_provider.request_redraw();
    }) {
        true
    } else {
        // Look again next time, from what was known before this look.
        *keeper = before;
        false
    }
}

/// The `ui_components::host::hand_back::HandBack` that records into `keeper`. A registration made while the keeper is
/// busy looking is dropped; the keeper's own fallbacks still apply.
pub(crate) fn hand_back_seam(
    keeper: Rc<RefCell<FocusKeeper>>,
) -> ui_components::host::hand_back::HandBack {
    ui_components::host::hand_back::HandBack::recording(Rc::new(
        move |surface: &MountedData, opener: &MountedData| {
            if let (Some(surface), Some(opener), Ok(mut keeper)) = (
                NodeRef::of(surface),
                NodeRef::of(opener),
                keeper.try_borrow_mut(),
            ) {
                let fallback = opener
                    .read(|doc| Candidates::from(doc, opener.node))
                    .unwrap_or_default();
                keeper.hand_back(surface.node, opener.node, fallback);
            }
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::FocusKeeper;
    use blitz_dom::{BaseDocument, DocumentConfig, NodeId};
    use blitz_html::HtmlDocument;

    fn found(doc: &BaseDocument, selector: &str) -> NodeId {
        doc.query_selector(selector).ok().flatten().unwrap()
    }

    /// The keyboard goes back to a list that leaves before the next look, drawn anew.
    #[test]
    fn what_was_just_given_the_keyboard_is_missed_when_it_goes() {
        let mut doc = HtmlDocument::from_html(
            r#"<div tabindex="-1"><b id="old" tabindex="0"></b><b id="new" tabindex="0" data-focus-home></b></div><i id="query" tabindex="0"></i>"#,
            DocumentConfig::default(),
        );
        let (old, new, query) = (
            found(&doc, "#old"),
            found(&doc, "#new"),
            found(&doc, "#query"),
        );
        let mut keeper = FocusKeeper::default();
        for node in [old, query] {
            doc.set_focus_to(node);
            assert_eq!(keeper.look(&doc), None);
        }
        doc.mutate().remove_and_drop_node(query);
        assert_eq!(keeper.look(&doc), Some(old));
        doc.set_focus_to(old);
        doc.mutate().remove_and_drop_node(old);
        assert_eq!(keeper.look(&doc), Some(new));
    }
}
