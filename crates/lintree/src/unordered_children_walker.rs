use crate::{TreeNodeRef, WalkableTree};
use std::marker::PhantomData;
use walker_traits::Walker;

#[derive(Copy, Clone)]
pub struct CopyRange([TreeNodeRef; 2]);
impl CopyRange {
    pub fn contains(&self, item: &TreeNodeRef) -> bool {
        item >= &self.0[0] && item < &self.0[1]
    }
}
pub struct UnorderedChildrenWalker<T> {
    parent: TreeNodeRef,
    range: Option<CopyRange>,
    position: TreeNodeRef,
    _t: PhantomData<T>,
}

impl<T> UnorderedChildrenWalker<T> {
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

impl<T: WalkableTree> Walker<T> for UnorderedChildrenWalker<T> {
    type Item = TreeNodeRef;
    fn next(&mut self, ctx: &T) -> Option<Self::Item> {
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
