use crate::{TreeNodeRef, WalkableTree};
use std::marker::PhantomData;

/// A range of rows that is `Copy`.
#[derive(Copy, Clone)]
pub struct CopyRange([TreeNodeRef; 2]);
impl CopyRange {
    /// Whether the row is in the range.
    pub fn contains(&self, item: &TreeNodeRef) -> bool {
        item >= &self.0[0] && item < &self.0[1]
    }
}
/// The walker behind [`WalkableTree::unordered_children_walker`]: the children of a node,
/// in the order the layout reaches them.
pub struct UnorderedChildrenWalker<T> {
    parent: TreeNodeRef,
    range: Option<CopyRange>,
    position: TreeNodeRef,
    _t: PhantomData<T>,
}

impl<T> UnorderedChildrenWalker<T> {
    /// The children of `n`.
    pub fn new(tree: &T, n: TreeNodeRef) -> Self
    where
        T: WalkableTree,
    {
        UnorderedChildrenWalker {
            parent: n,
            range: tree
                .get_descendant_range(n)
                .map(|r| CopyRange([r.start, r.end])),
            position: n,
            _t: Default::default(),
        }
    }
}

impl<T: WalkableTree> UnorderedChildrenWalker<T>
{
    /// The walk as an iterator over `tree`.
    pub fn iter<'a>(mut self, tree: &'a T) -> impl Iterator<Item = TreeNodeRef> + use<'a, T> {
        std::iter::from_fn(move || self.next(tree))
    }

    /// One step of the walk. The walker does not hold the tree: it is given at each step.
    pub fn next(&mut self, ctx: &T) -> Option<TreeNodeRef> {
        if let Some(r) = self.range {
            //starting
            if self.parent == self.position {
                if let Some(next_position) = ctx.get_unordered_first_child(self.parent) {
                    self.position = next_position;
                    Some(next_position)
                } else {
                    None
                }
            } else if r.contains(&self.position) {
                if let Some(next_position) = ctx.skip(self.position) {
                    if r.contains(&next_position) {
                        self.position = next_position;
                        Some(next_position)
                    } else {
                        self.position = next_position;
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        }
    }
}
