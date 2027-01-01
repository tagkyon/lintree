use crate::layouts::post_order::PostOrderLayout;
use crate::node_ref::NodeRef;
use crate::unordered_children_walker::UnorderedChildrenWalker;
use crate::{LinearTree, TreeLayout};
use std::marker::PhantomData;
use walker_traits::Walker;

pub struct PostOrderWalkTrace<T> {
    destination: NodeRef,
    next_down: Option<NodeRef>,
    stack: Vec<NodeRef>,
    _t: PhantomData<T>,
}

impl<T> PostOrderWalkTrace<T> {
    pub fn new(tree: &T, destination: NodeRef) -> Self
    where
        T: LinearTree,
    {
        if destination.pos() >= tree.len() {
            panic!("NodeRef out of bounds");
        }

        PostOrderWalkTrace {
            destination,
            next_down: None,
            stack: Vec::new(),
            _t: Default::default(),
        }
    }
}
impl<T: LinearTree> Walker<T> for PostOrderWalkTrace<T> {
    type Item = NodeRef;

    fn next(&mut self, ctx: &T) -> Option<Self::Item> {
        if let Some(next_down) = self.next_down {
            if let Some(next) = self.stack.pop() {
                Some(next)
            } else if next_down == self.destination {
                None
            } else {
                let mut w: UnorderedChildrenWalker<T, PostOrderLayout> =
                    UnorderedChildrenWalker::new(ctx, next_down).unwrap();
                let mut start_push = false;
                while let Some(child) = w.next(ctx) {
                    if start_push {
                        self.stack.push(child);
                    } else {
                        let range = PostOrderLayout::get_descendant_range(ctx, child);
                        if child == self.destination {
                            start_push = true;
                            self.next_down = Some(child);
                            continue;
                        }
                        if let Some(r) = range {
                            if r.contains(&self.destination) {
                                self.next_down = Some(child);
                                start_push = true;
                            }
                        }
                    }
                }
                Some(next_down)
            }
        } else {
            let root = PostOrderLayout::root(ctx).unwrap();
            return if root == self.destination {
                None
            } else {
                let mut w: UnorderedChildrenWalker<T, PostOrderLayout> =
                    UnorderedChildrenWalker::new(ctx, root).unwrap();
                let mut start_push = false;
                while let Some(child) = w.next(ctx) {
                    if start_push {
                        self.stack.push(child);
                    } else {
                        let range = PostOrderLayout::get_descendant_range(ctx, child);
                        if child == self.destination {
                            start_push = true;
                            self.next_down = Some(child);
                            continue;
                        }
                        if let Some(r) = range {
                            if r.contains(&self.destination) {
                                self.next_down = Some(child);
                                start_push = true;
                            }
                        }
                    }
                }
                Some(root)
            };
        }
    }
}
