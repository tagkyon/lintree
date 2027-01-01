/// A cursor over a tree: down, right and up.
pub mod cursor;
mod euler_tour;
mod euler_tour_with_filter;
mod post_order_walker;
mod pre_order_walker;

pub use crate::layouts::post_order::euler_tour::PostOrderLayoutEulerTourWalker;
pub use crate::layouts::post_order::euler_tour_with_filter::PostOrderLayoutEulerTourWithFilterWalker;
pub use crate::layouts::post_order::post_order_walker::PostOrderLayoutNaturalWalker;
pub use crate::layouts::post_order::pre_order_walker::PostOrderLayoutPreOrderWalker;
use crate::layouts::TreeLayout;
use crate::{
    EulerTourEvent, LinearTree, PostOrderEvent, PreOrderEvent, TreeNodeRef, WithDescendant,
    WithDescendantNext,
};
use std::cmp::Ordering;
use std::ops::Range;

/// The walker behind [`TreeLayout::skip_reverse_walker`]: a number of nodes, starting at
/// one and going on with `skip`.
pub struct SkipReversePostOrderWalker {
    current_node: Option<TreeNodeRef>,
    remain: usize,
}

impl SkipReversePostOrderWalker {
    /// Starts at `source` and emits `node_count` nodes, moving with `skip`.
    pub fn new(source: TreeNodeRef, node_count: usize) -> Self {
        SkipReversePostOrderWalker {
            current_node: Some(source),
            remain: node_count,
        }
    }

    /// The walk as an iterator over `tree`.
    pub fn iter<'a, T>(mut self, tree: &'a T) -> impl Iterator<Item = TreeNodeRef> + use<'a, T>
    where
        T: WithDescendant,
    {
        std::iter::from_fn(move || self.next(tree))
    }

    /// One step of the walk. The walker does not hold the tree: it is given at each step.
    pub fn next<T>(&mut self, ctx: &T) -> Option<TreeNodeRef>
    where
        T: WithDescendant,
    {
        if self.remain == 0 {
            None
        } else {
            if let Some(emit) = self.current_node.take() {
                self.current_node = PostOrderLayout::skip(ctx, emit);
                self.remain -= 1;
                Some(emit)
            } else {
                unreachable!("invalid logic, trying to emit more than existing nodes")
            }
        }
    }
}
/// The post-order layout: a branch comes after its children, and the root is the last
/// row. The nodes under a row are the rows right before it.
#[derive(Clone, Debug)]
pub struct PostOrderLayout {}
impl PostOrderLayout {
    /// The first row of a tree.
    pub fn start() -> TreeNodeRef {
        TreeNodeRef::new(0)
    }
}
impl TreeLayout for PostOrderLayout {
    #[inline(always)]
    fn root<T: LinearTree>(tree: &T) -> Option<TreeNodeRef> {
        if tree.is_empty() {
            None
        } else {
            Some(TreeNodeRef::new(tree.len() - 1))
        }
    }
    #[inline(always)]
    fn is_root<T: WithDescendant>(tree: &T, node: TreeNodeRef) -> bool {
        tree.len() == node.pos() + 1
    }
    #[inline(always)]
    fn get_descendant_range<T: WithDescendant>(
        tree: &T,
        n: TreeNodeRef,
    ) -> Option<Range<TreeNodeRef>> {
        let d = tree.get_descendants_count(n);
        if d > 0 {
            Some(Range {
                start: TreeNodeRef::new(n.pos() - d),
                end: n,
            })
        } else {
            None
        }
    }
    #[inline(always)]
    fn get_descendant_range_next<T: WithDescendantNext>(
        tree: &T,
        n: TreeNodeRef,
    ) -> Option<Range<TreeNodeRef>> {
        let d = tree.get_descendants_count(n);
        if d > 0 {
            Some(Range {
                start: TreeNodeRef::new(n.pos() - d),
                end: n,
            })
        } else {
            None
        }
    }

    fn post_order_walker<T: WithDescendant>(
        tree: &T,
    ) -> impl Iterator<Item = PostOrderEvent<T::Tag>> {
        PostOrderLayoutNaturalWalker::new().iter(tree)
    }

    fn euler_tour<T: WithDescendant>(tree: &T) -> impl Iterator<Item = EulerTourEvent<T::Tag>> {
        PostOrderLayoutEulerTourWalker::new(tree).iter(tree)
    }
    fn euler_tour_with_filter<T: WithDescendant, F: FnMut(&T, TreeNodeRef) -> bool>(
        tree: &T,
        filter: F,
    ) -> impl Iterator<Item = EulerTourEvent<T::Tag>> {
        PostOrderLayoutEulerTourWithFilterWalker::new(tree, filter).iter(tree)
    }

    fn euler_tour_from<T: WithDescendant>(
        tree: &T,
        n: TreeNodeRef,
    ) -> impl Iterator<Item = EulerTourEvent<T::Tag>> {
        PostOrderLayoutEulerTourWalker::from_node(tree, n).iter(tree)
    }

    fn pre_order_walker<T: WithDescendant>(
        tree: &T,
    ) -> impl Iterator<Item = PreOrderEvent<T::Tag>> {
        PostOrderLayoutPreOrderWalker::new(tree).iter(tree)
    }

    fn pre_order_walker_from<T: WithDescendant>(
        tree: &T,
        node: TreeNodeRef,
    ) -> impl Iterator<Item = PreOrderEvent<T::Tag>> {
        PostOrderLayoutPreOrderWalker::from(tree, node).iter(tree)
    }
    /*fn post_order_walker_from(_: &T, node: TreeNodeRef) -> Self::PostOrderWalker {
        PostOrderLayoutNaturalWalker::from(node)
    }*/

    /*fn walk_trace_walker(tree: &T, n: TreeNodeRef) -> Self::WalkTraceWalker {
        PostOrderWalkTrace::new(tree, n)
    }*/

    fn get_unordered_first_child<T: WithDescendant>(
        tree: &T,
        n: TreeNodeRef,
    ) -> Option<TreeNodeRef> {
        if tree.is_branch(n) {
            Some(TreeNodeRef::new(n.pos() - 1))
        } else {
            None
        }
    }

    fn skip<T: WithDescendant>(tree: &T, n: TreeNodeRef) -> Option<TreeNodeRef> {
        if n.pos() == 0 {
            None
        } else {
            let des = tree.get_descendants_count(n);
            if des > 0 {
                let sum = des + 1;
                if sum > n.pos() {
                    None
                } else {
                    Some(TreeNodeRef(n.pos() - sum))
                }
            } else {
                Some(TreeNodeRef(n.pos() - 1))
            }
        }
    }
    fn skip_next<T: WithDescendantNext>(tree: &T, n: TreeNodeRef) -> Option<TreeNodeRef> {
        if n.pos() == 0 {
            None
        } else {
            let des = tree.get_descendants_count(n);
            if des > 0 {
                let sum = des + 1;
                if sum > n.pos() {
                    None
                } else {
                    Some(TreeNodeRef(n.pos() - sum))
                }
            } else {
                Some(TreeNodeRef(n.pos() - 1))
            }
        }
    }
    #[inline(always)]
    fn could_next_skip_or_child_be_ancestor_of<T: WithDescendant>(
        tree: &T,
        current_node: TreeNodeRef,
        potential_descendant: TreeNodeRef,
    ) -> bool {
        current_node > potential_descendant
    }

    fn skip_reverse_walker<T: WithDescendant>(
        tree: &T,
        source: TreeNodeRef,
        node_count: usize,
    ) -> impl Iterator<Item = TreeNodeRef> {
        SkipReversePostOrderWalker::new(source, node_count).iter(tree)
    }

    //start with None and always use the output of this function to compute next child
    fn next_unordered_child<T: WithDescendant>(
        tree: &T,
        parent: TreeNodeRef,
        prev_child: Option<TreeNodeRef>,
    ) -> Option<TreeNodeRef> {
        let nc = if let Some(pc) = prev_child {
            Self::skip(tree, pc)?
        } else if parent.pos() == 0 {
            return None;
        } else {
            TreeNodeRef(parent.0 - 1)
        };
        if Self::is_descendant_of(tree, nc, parent) {
            Some(nc)
        } else {
            None
        }
    }

    #[inline(always)]
    fn construction_order_cmp<T: LinearTree>(
        tree: &T,
        left: TreeNodeRef,
        right: TreeNodeRef,
    ) -> Ordering {
        left.cmp(&right)
    }
}
