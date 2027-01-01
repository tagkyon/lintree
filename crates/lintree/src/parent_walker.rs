use crate::{TreeNodeRef, WalkableTree};
use std::marker::PhantomData;

/// The walker behind [`WalkableTree::ancestors_walker`]: the nodes a node is under, from
/// the root down to its parent.
pub struct AncestorsWalker<T> {
    current: Option<TreeNodeRef>,
    target: TreeNodeRef,
    start_from: Option<TreeNodeRef>,
    _t: PhantomData<T>,
}

impl<T> AncestorsWalker<T> {
    /// The ancestors of `target`, from the root. `None` when `target` is not a row of the
    /// tree.
    pub fn new(target: TreeNodeRef, on: &T) -> Option<Self>
    where
        T: WalkableTree,
    {
        if target.pos() < on.len() {
            Some(AncestorsWalker {
                current: None,
                target,
                start_from: None,
                _t: Default::default(),
            })
        } else {
            None
        }
    }
    /// The ancestors of `target`, from `from_ancestor`. `None` when `target` is not under it.
    pub fn start_from(from_ancestor: TreeNodeRef, target: TreeNodeRef, on: &T) -> Option<Self>
    where
        T: WalkableTree,
    {
        if from_ancestor != target && on.is_descendant_of(target, from_ancestor) {
            return Some(AncestorsWalker {
                current: None,
                target,
                start_from: Some(from_ancestor),
                _t: Default::default(),
            });
        }
        None
    }
}

impl<T: WalkableTree> AncestorsWalker<T>
{
    /// The walk as an iterator over `tree`.
    pub fn iter<'a>(mut self, tree: &'a T) -> impl Iterator<Item = TreeNodeRef> + use<'a, T> {
        std::iter::from_fn(move || self.next(tree))
    }

    /// One step of the walk. The walker does not hold the tree: it is given at each step.
    pub fn next(&mut self, ctx: &T) -> Option<TreeNodeRef> {
        //starting
        if let Some(prev_parent) = self.current {
            if prev_parent == self.target {
                None
            } else {
                for child in ctx.unordered_children_walker(prev_parent) {
                    if child == self.target {
                        self.current = Some(self.target);
                        return None;
                    } else if ctx.is_descendant_of(self.target, child) {
                        self.current = Some(child);
                        return Some(child);
                    } else {
                        continue;
                    }
                }
                unreachable!()
            }
        } else if let Some(start) = self.start_from.or_else(|| ctx.root()) {
            if ctx.is_descendant_of(self.target, start) {
                self.current = Some(start);
                if start == self.target {
                    None
                } else {
                    Some(start)
                }
            } else {
                self.current = Some(self.target);
                None
            }
        } else {
            return None;
        }
    }
}
