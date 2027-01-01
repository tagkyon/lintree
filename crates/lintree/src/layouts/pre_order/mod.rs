use crate::layouts::pre_order::post_oder_walk_trace::PreOrderWalkTrace;
use crate::layouts::pre_order::post_order_walker::PreOrderLayoutPostOrderWalker;
use crate::layouts::TreeLayout;
use crate::node_ref::NodeRef;
use crate::LinearTree;
use std::ops::Range;

pub mod post_oder_walk_trace;
pub mod post_order_walker;

#[derive(Clone, Debug)]
pub struct PreOrderLayout {}

impl<T: LinearTree> TreeLayout<T> for PreOrderLayout {
    type PostOrderWalker =
        PreOrderLayoutPostOrderWalker<T, T::DataAccessor, T::LeafData, T::BranchData>;
    type WalkTraceWalker = PreOrderWalkTrace<T>;

    fn root(tree: &T) -> Option<NodeRef> {
        if tree.is_empty() {
            None
        } else {
            Some(NodeRef::new(0))
        }
    }

    fn get_descendant_range(tree: &T, n: NodeRef) -> Option<Range<NodeRef>> {
        if n.pos() < tree.len() {
            if tree.is_branch(n) {
                let d = tree.get_descendants_count(n).unwrap();
                Some(Range {
                    start: n,
                    end: NodeRef::new(n.pos() + d.get()),
                })
            } else {
                None
            }
        } else {
            None
        }
    }
    fn post_order_walker(_: &T) -> Self::PostOrderWalker {
        PreOrderLayoutPostOrderWalker::new(None, T::get_accessor())
    }
    fn post_order_walker_from(_: &T, root: NodeRef) -> Self::PostOrderWalker {
        PreOrderLayoutPostOrderWalker::new(Some(root), T::get_accessor())
    }

    fn walk_trace_walker(tree: &T, n: NodeRef) -> Self::WalkTraceWalker {
        PreOrderWalkTrace::new(tree, n)
    }

    fn get_first_child(tree: &T, n: NodeRef) -> Option<NodeRef> {
        if tree.is_branch(n) {
            Some(NodeRef::new(n.pos() + 1))
        } else {
            None
        }
    }

    fn ignore_descendants(tree: &T, n: NodeRef) -> Option<NodeRef> {
        let descendants_count = tree
            .get_descendants_count(n)
            .map(|d| d.get())
            .unwrap_or_default();
        let next = n.pos() + descendants_count;
        if next == 0 {
            None
        } else {
            Some(NodeRef::new(next + 1))
        }
    }
}
