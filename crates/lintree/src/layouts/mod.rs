pub mod post_order;

use std::cmp::Ordering;
//pub mod pre_order;
use crate::{
    EulerTourEvent, LinearTree, PostOrderEvent, PreOrderEvent, TreeNodeRef, WithDescendant,
    WithDescendantNext,
};
use std::ops::Range;
use walker_traits::Walker;

pub trait TreeLayout {
    //type EulerTourWalker: Walker<Self, Item = TreeNodeRef>;

    fn root<T: WithDescendant>(tree: &T) -> Option<TreeNodeRef>;
    #[inline(always)]
    fn is_root<T: WithDescendant>(tree: &T, n: TreeNodeRef) -> bool {
        if let Some(r) = Self::root(tree) {
            r == n
        } else {
            false
        }
    }
    fn get_descendant_range<T: WithDescendant>(
        tree: &T,
        n: TreeNodeRef,
    ) -> Option<Range<TreeNodeRef>>;
    fn get_descendant_range_next<T: WithDescendantNext>(
        tree: &T,
        n: TreeNodeRef,
    ) -> Option<Range<TreeNodeRef>>;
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

    fn post_order_walker<T: WithDescendant>(
        tree: &T,
    ) -> impl Walker<T, Item = PostOrderEvent<T::Tag>>;
    fn euler_tour<T: WithDescendant>(tree: &T) -> impl Walker<T, Item = EulerTourEvent<T::Tag>>;
    fn euler_tour_with_filter<T: WithDescendant, F: FnMut(&T, TreeNodeRef) -> bool>(
        tree: &T,
        filter: F,
    ) -> impl Walker<T, Item = EulerTourEvent<T::Tag>>;
    fn euler_tour_from<T: WithDescendant>(
        tree: &T,
        n: TreeNodeRef,
    ) -> impl Walker<T, Item = EulerTourEvent<T::Tag>>;

    fn pre_order_walker<T: WithDescendant>(
        tree: &T,
    ) -> impl Walker<T, Item = PreOrderEvent<T::Tag>>;
    fn pre_order_walker_from<T: WithDescendant>(
        tree: &T,
        node: TreeNodeRef,
    ) -> impl Walker<T, Item = PreOrderEvent<T::Tag>>;

    //fn post_order_walker_from(tree: &T, root: TreeNodeRef) -> Self::PostOrderWalker;
    //fn walk_trace_walker(tree: &T, n: TreeNodeRef) -> Self::WalkTraceWalker;
    fn get_unordered_first_child<T: WithDescendant>(
        tree: &T,
        n: TreeNodeRef,
    ) -> Option<TreeNodeRef>;
    /// skip a node an all its descendant return next node in the linearized walk if exist
    fn skip<T: WithDescendant>(tree: &T, n: TreeNodeRef) -> Option<TreeNodeRef>;
    fn skip_next<T: WithDescendantNext>(tree: &T, n: TreeNodeRef) -> Option<TreeNodeRef>;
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
    ) -> impl Walker<T, Item = TreeNodeRef>;

    fn next_unordered_child<T: WithDescendant>(
        tree: &T,
        parent: TreeNodeRef,
        prev_child: Option<TreeNodeRef>,
    ) -> Option<TreeNodeRef>;
    fn construction_order_cmp<T: LinearTree>(
        tree: &T,
        left: TreeNodeRef,
        right: TreeNodeRef,
    ) -> Ordering;
    //least common ancestor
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
