use crate::layouts::post_order::PostOrderLayout;
use crate::node_ref::NodeRef;
use crate::unordered_children_walker::UnorderedChildrenWalker;
use crate::{LinearTree, TreeLayout};
use std::marker::PhantomData;
use walker_traits::Walker;

pub struct PreOrderWalkTrace<T> {
    destination: NodeRef,
    next_down: Option<NodeRef>,
    stack: Vec<NodeRef>,
    _t: PhantomData<T>,
}

impl<T> PreOrderWalkTrace<T> {
    pub fn new(tree: &T, destination: NodeRef) -> Self
    where
        T: LinearTree,
    {
        todo!()
    }
}
impl<T: LinearTree> Walker<T> for PreOrderWalkTrace<T> {
    type Item = NodeRef;

    fn next(&mut self, ctx: &T) -> Option<Self::Item> {
        todo!()
    }
}
