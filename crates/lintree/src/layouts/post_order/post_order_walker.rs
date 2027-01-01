use crate::{LinearTree, PostOrderEvent, TreeNodeRef};
use std::marker::PhantomData;
use walker_traits::Walker;

pub struct PostOrderLayoutNaturalWalker<T> {
    index: usize,
    _tree: PhantomData<T>,
}
impl<T> PostOrderLayoutNaturalWalker<T> {
    pub fn new() -> Self {
        PostOrderLayoutNaturalWalker {
            index: 0,
            _tree: Default::default(),
        }
    }
}

impl<T: LinearTree> Walker<T> for PostOrderLayoutNaturalWalker<T> {
    type Item = PostOrderEvent<T::Tag>;

    fn next(&mut self, ctx: &T) -> Option<Self::Item> {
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
