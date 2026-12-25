//! Where the keyboard may land when the element meant to have it is gone: a run
//! of focusable elements, nearest first, remembered while they were in the document.
//!
//! Remembered, not read at the moment of focusing, because Blitz severs a removed node from its
//! parent: by the time the removed-focus fallback runs, the element it
//! meant is no longer anyone's child and its ancestors cannot be walked. Each candidate is
//! checked for life at the moment of focusing (still in the document, still the same kind of
//! element, still focusable), so a candidate that has gone too is skipped for the next.

use blitz_dom::{BaseDocument, LocalName, Node, NodeId};

/// How many remembered elements each layer (the app's own tree, and each overlay) keeps: room for
/// a focused element's focusable ancestors and a few that had the keyboard before it.
const PER_LAYER: usize = 8;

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

    /// These candidates without those that have left `doc`, each at its first place only, and
    /// only the nearest [`PER_LAYER`] of each layer: a history that grew with every move would
    /// never end, and the layer under an overlay keeps its own however far the keyboard roves
    /// above it.
    pub(crate) fn live_once(self, doc: &BaseDocument) -> Candidates {
        let live = self.0.into_iter().filter(|mark| mark.is_here(doc));
        Candidates(few_per_layer(live, |mark| layer_of(doc, mark.node)))
    }

    /// These candidates, then `more`.
    pub(crate) fn then(&self, more: &Candidates) -> Candidates {
        Candidates(self.0.iter().chain(more.0.iter()).cloned().collect())
    }
}

/// `items` in order, each once, and no more than [`PER_LAYER`] of any one layer.
fn few_per_layer<T: PartialEq, L: PartialEq>(
    items: impl IntoIterator<Item = T>,
    layer: impl Fn(&T) -> L,
) -> Vec<T> {
    let mut kept: Vec<(T, L)> = Vec::new();
    for item in items {
        let at = layer(&item);
        let full = kept.iter().filter(|(_, other)| *other == at).count() >= PER_LAYER;
        if !full && !kept.iter().any(|(other, _)| *other == item) {
            kept.push((item, at));
        }
    }
    kept.into_iter().map(|(item, _)| item).collect()
}

/// Whether `a` and `b` stand in one overlay: a floating surface, not the app's own tree.
pub(crate) fn same_surface(doc: &BaseDocument, a: NodeId, b: NodeId) -> bool {
    layer_of(doc, a).is_some_and(|layer| layer_of(doc, b) == Some(layer))
}

/// The overlay `node` stands in (the outermost element with a `data-layer`), `None` for the
/// app's own tree.
pub(crate) fn layer_of(doc: &BaseDocument, node: NodeId) -> Option<NodeId> {
    std::iter::successors(doc.get_node(node), |node| {
        node.parent.and_then(|id| doc.get_node(id))
    })
    .filter(|node| {
        node.element_data()
            .is_some_and(|element| element.attr(LocalName::from("data-layer")).is_some())
    })
    .last()
    .map(|node| node.id)
}

#[cfg(test)]
mod tests {
    use super::{PER_LAYER, few_per_layer};

    #[test]
    fn a_long_history_keeps_a_few_of_each_layer_and_the_older_layer_survives() {
        // (layer, element): many moves inside layer 1, then what had the keyboard under it.
        let history = (0..1000)
            .map(|element| (1, element % 500))
            .chain([(0, 7), (0, 7), (0, 8)]);
        let kept = few_per_layer(history, |&(layer, _)| layer);
        let want: Vec<(i32, i32)> = (0..)
            .take(PER_LAYER)
            .map(|element| (1, element))
            .chain([(0, 7), (0, 8)])
            .collect();
        assert_eq!(kept, want);
    }
}
