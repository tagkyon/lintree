/// The post-order layout: a branch comes after its children, and the root is the last row.
pub mod post_order;

use std::cmp::Ordering;
//pub mod pre_order;
use crate::{
    EulerTourEvent, LinearTree, PostOrderEvent, PreOrderEvent, TreeNodeRef, WithDescendant,
    WithDescendantNext,
};
use std::ops::Range;

/// The order of the rows of a tree, and what follows from it. A tree names its layout as
/// [`WalkableTree::Layout`](crate::WalkableTree::Layout), and the methods of the tree ask
/// the layout.
///
/// [`PostOrderLayout`](crate::PostOrderLayout) is the one that is built.
pub trait TreeLayout {
    //type EulerTourWalker: Walker<Self, Item = TreeNodeRef>;

    /// The root of the tree. `None` when the tree is empty.
    fn root<T: WithDescendant>(tree: &T) -> Option<TreeNodeRef>;
    /// Whether the node is the root.
    #[inline(always)]
    fn is_root<T: WithDescendant>(tree: &T, n: TreeNodeRef) -> bool {
        if let Some(r) = Self::root(tree) {
            r == n
        } else {
            false
        }
    }
    /// The rows of the nodes under a node. `None` for a leaf.
    fn get_descendant_range<T: WithDescendant>(
        tree: &T,
        n: TreeNodeRef,
    ) -> Option<Range<TreeNodeRef>>;
    /// [`TreeLayout::get_descendant_range`] for a [`WithDescendantNext`].
    fn get_descendant_range_next<T: WithDescendantNext>(
        tree: &T,
        n: TreeNodeRef,
    ) -> Option<Range<TreeNodeRef>>;
    /// Whether `node` is under `ancestor`. A node is not under itself.
    fn is_descendant_of<T: WithDescendant>(
        tree: &T,
        node: TreeNodeRef,
        ancestor: TreeNodeRef,
    ) -> bool {
        if let Some(range) = Self::get_descendant_range(tree, ancestor) {
            range.contains(&node)
        } else {
            false
        }
    }

    /// Every node after its children.
    fn post_order_walker<T: WithDescendant>(
        tree: &T,
    ) -> impl Iterator<Item = PostOrderEvent<T::Tag>>;
    /// The euler tour of the tree.
    fn euler_tour<T: WithDescendant>(tree: &T) -> impl Iterator<Item = EulerTourEvent<T::Tag>>;
    /// The euler tour without the nodes `filter` refuses, and without what is under them.
    fn euler_tour_with_filter<T: WithDescendant, F: FnMut(&T, TreeNodeRef) -> bool>(
        tree: &T,
        filter: F,
    ) -> impl Iterator<Item = EulerTourEvent<T::Tag>>;
    /// The euler tour of `n` and what is under it.
    fn euler_tour_from<T: WithDescendant>(
        tree: &T,
        n: TreeNodeRef,
    ) -> impl Iterator<Item = EulerTourEvent<T::Tag>>;

    /// Every node before its children.
    fn pre_order_walker<T: WithDescendant>(
        tree: &T,
    ) -> impl Iterator<Item = PreOrderEvent<T::Tag>>;
    /// The pre-order walk of `node` and what is under it.
    fn pre_order_walker_from<T: WithDescendant>(
        tree: &T,
        node: TreeNodeRef,
    ) -> impl Iterator<Item = PreOrderEvent<T::Tag>>;

    //fn post_order_walker_from(tree: &T, root: TreeNodeRef) -> Self::PostOrderWalker;
    //fn walk_trace_walker(tree: &T, n: TreeNodeRef) -> Self::WalkTraceWalker;
    /// The child of `n` the layout reaches first. `None` for a leaf.
    fn get_unordered_first_child<T: WithDescendant>(
        tree: &T,
        n: TreeNodeRef,
    ) -> Option<TreeNodeRef>;
    /// skip a node an all its descendant return next node in the linearized walk if exist
    fn skip<T: WithDescendant>(tree: &T, n: TreeNodeRef) -> Option<TreeNodeRef>;
    /// [`TreeLayout::skip`] for a [`WithDescendantNext`].
    fn skip_next<T: WithDescendantNext>(tree: &T, n: TreeNodeRef) -> Option<TreeNodeRef>;
    /// The sibling that comes after `n` in the order of [`TreeLayout::skip`], when it is
    /// still under `parent`.
    fn next_sibling<T: WithDescendant>(
        tree: &T,
        n: TreeNodeRef,
        parent: TreeNodeRef,
    ) -> Option<TreeNodeRef> {
        if let Some(n) = Self::skip(tree, n) {
            if Self::is_descendant_of(tree, n, parent) {
                Some(n)
            } else {
                None
            }
        } else {
            None
        }
    }
    /// check if after use skip in the current node the result node could potentially be ancestor of
    /// the potential_descendant
    fn could_next_skip_or_child_be_ancestor_of<T: WithDescendant>(
        tree: &T,
        current_node: TreeNodeRef,
        potential_descendant: TreeNodeRef,
    ) -> bool;

    /// start a walk at node and move to the next node using skip
    /// this is done in reverse order
    /// - a
    ///   b
    ///   c
    /// skip_reverse_walker(c, 2) will emit c and b
    fn skip_reverse_walker<T: WithDescendant>(
        tree: &T,
        source: TreeNodeRef,
        node_count: usize,
    ) -> impl Iterator<Item = TreeNodeRef>;

    /// The child of `parent` after `prev_child`, in the order the layout reaches them. Start
    /// with `None`, and give back what it answered to get the next one.
    fn next_unordered_child<T: WithDescendant>(
        tree: &T,
        parent: TreeNodeRef,
        prev_child: Option<TreeNodeRef>,
    ) -> Option<TreeNodeRef>;
    /// Compares two nodes by the order they were built in.
    fn construction_order_cmp<T: LinearTree>(
        tree: &T,
        left: TreeNodeRef,
        right: TreeNodeRef,
    ) -> Ordering;
    //least common ancestor
    /// The least common ancestor of two nodes: the lowest node that has both under it, or is
    /// one of them.
    fn lca<T: WithDescendant>(tree: &T, left: TreeNodeRef, right: TreeNodeRef) -> TreeNodeRef {
        let (left, right) = match Self::construction_order_cmp(tree, left, right) {
            Ordering::Less => (right, left),
            Ordering::Equal => return left,
            _ => (left, right),
        };
        if Self::is_descendant_of(tree, right, left) {
            return left;
        }
        let mut prev_ancestor = Self::root(tree).unwrap();

        'main: loop {
            let mut maybe_next_ancestor =
                Self::get_unordered_first_child(tree, prev_ancestor).unwrap();
            loop {
                if Self::is_descendant_of(tree, left, maybe_next_ancestor) {
                    if Self::is_descendant_of(tree, right, maybe_next_ancestor) {
                        prev_ancestor = maybe_next_ancestor;
                        continue 'main;
                    } else {
                        return prev_ancestor;
                    }
                } else if let Some(maybe_sibling) =
                    Self::next_sibling(tree, maybe_next_ancestor, prev_ancestor)
                {
                    if !Self::could_next_skip_or_child_be_ancestor_of(tree, maybe_sibling, left) {
                        return prev_ancestor;
                    }
                    maybe_next_ancestor = maybe_sibling;
                    continue;
                } else {
                    return prev_ancestor;
                }
            }
        }
    }
}
