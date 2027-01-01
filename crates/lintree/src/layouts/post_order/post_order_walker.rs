use crate::{LinearTree, PostOrderEvent, TreeNodeRef};
use std::marker::PhantomData;

/// The walker of the post-order walk: the rows in order.
pub struct PostOrderLayoutNaturalWalker<T> {
    index: usize,
    _tree: PhantomData<T>,
}
impl<T> PostOrderLayoutNaturalWalker<T> {
    /// A walker at the first row.
    pub fn new() -> Self {
        PostOrderLayoutNaturalWalker {
            index: 0,
            _tree: Default::default(),
        }
    }
}

impl<T: LinearTree> PostOrderLayoutNaturalWalker<T>
{
    /// The walk as an iterator over `tree`.
    pub fn iter<'a>(mut self, tree: &'a T) -> impl Iterator<Item = PostOrderEvent<T::Tag>> + use<'a, T> {
        std::iter::from_fn(move || self.next(tree))
    }

    /// One step of the walk. The walker does not hold the tree: it is given at each step.
    pub fn next(&mut self, ctx: &T) -> Option<PostOrderEvent<T::Tag>> {
        if self.index >= ctx.len() {
            None
        } else if ctx.get_child_count(TreeNodeRef(self.index)) == 0 {
            let node = TreeNodeRef(self.index);
            self.index += 1;
            Some(PostOrderEvent::Leaf {
                node,
                tag: ctx.get_tag(node),
            })
        } else {
            let node = TreeNodeRef(self.index);
            self.index += 1;
            Some(PostOrderEvent::Branch {
                node,
                child_count: ctx.get_child_count(node),
                tag: ctx.get_tag(node),
            })
        }
    }
}
