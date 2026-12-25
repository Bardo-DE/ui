//! Where the keyboard may land when the element meant to have it is gone: a run
//! of focusable elements, nearest first, remembered while they were in the document.
//!
//! Remembered, not read at the moment of focusing, because Blitz severs a removed node from its
//! parent: by the time the removed-focus fallback runs, the element it
//! meant is no longer anyone's child and its ancestors cannot be walked. Each candidate is
//! checked for life at the moment of focusing (still in the document, still the same kind of
//! element, still focusable), so a candidate that has gone too is skipped for the next.

use blitz_dom::{BaseDocument, LocalName, Node, NodeId};

/// One remembered element: its id, and its tag, so an id Blitz reused for a new element of
/// another kind is not taken for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Mark {
    node: NodeId,
    tag: LocalName,
}

impl Mark {
    /// The element `node` is, if it is an element.
    pub(crate) fn of(node: &Node) -> Option<Mark> {
        node.element_data().map(|element| Mark {
            node: node.id,
            tag: element.name.local.clone(),
        })
    }

    /// The remembered node's id.
    pub(crate) fn node(&self) -> NodeId {
        self.node
    }

    /// Whether the element is still in `doc`, with the same tag: false once it is removed or its
    /// id now names another kind of element.
    pub(crate) fn is_here(&self, doc: &BaseDocument) -> bool {
        doc.get_node(self.node).is_some_and(|node| {
            node.flags.is_in_document()
                && node
                    .element_data()
                    .is_some_and(|element| element.name.local == self.tag)
        })
    }

    /// Whether the element is still in `doc` and can take the keyboard.
    fn takes_focus(&self, doc: &BaseDocument) -> bool {
        self.is_here(doc) && doc.get_node(self.node).is_some_and(can_hold)
    }
}

/// Whether `node` can have the keyboard: a control, or any `tabindex`. One of `-1` is no Tab stop
/// (Blitz's `is_focussable` says no), but a press or the app gives it the keyboard, as a sheet's
/// or a popover's surface has.
fn can_hold(node: &Node) -> bool {
    node.is_focussable()
        || node.element_data().is_some_and(|element| {
            element
                .attr_parsed::<i32>(LocalName::from("tabindex"))
                .is_some()
        })
}

/// Focusable elements, nearest first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Candidates(Vec<Mark>);

impl Candidates {
    /// `start` (if focusable) and each focusable ancestor of it, as `doc` has them now.
    pub(crate) fn from(doc: &BaseDocument, start: NodeId) -> Candidates {
        Candidates(
            std::iter::successors(doc.get_node(start), |node| {
                node.parent.and_then(|id| doc.get_node(id))
            })
            .filter(|node| can_hold(node))
            .filter_map(Mark::of)
            .collect(),
        )
    }

    /// The first candidate that can take the keyboard in `doc` now.
    pub(crate) fn first_live(&self, doc: &BaseDocument) -> Option<NodeId> {
        self.0
            .iter()
            .find(|mark| mark.takes_focus(doc))
            .map(Mark::node)
    }

    /// The remembered nodes' ids, nearest first.
    pub(crate) fn nodes(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.0.iter().map(Mark::node)
    }

    /// These candidates without those that have left `doc`, each at its first place only.
    pub(crate) fn live_once(self, doc: &BaseDocument) -> Candidates {
        let mut kept: Vec<Mark> = Vec::new();
        for mark in self.0 {
            if mark.is_here(doc) && !kept.contains(&mark) {
                kept.push(mark);
            }
        }
        Candidates(kept)
    }

    /// These candidates, then `more`.
    pub(crate) fn then(&self, more: &Candidates) -> Candidates {
        Candidates(self.0.iter().chain(more.0.iter()).cloned().collect())
    }
}
