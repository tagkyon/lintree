use crate::layouts::post_order::PostOrderLayout;
use crate::node_ref::NodeRef;
use crate::{DFSPostOrderEvent, DataAccessor, LinearTree, TreeLayout};
use std::marker::PhantomData;
use walker_traits::Walker;

#[derive(Debug, Copy, Clone)]
enum PreOrderLayoutPostOrderWalkerState {
    UnStarted,
    Continue,
    Completed,
}

pub struct PreOrderLayoutPostOrderWalker<T, DA, LD, BD> {
    root: Option<NodeRef>,
    state: PreOrderLayoutPostOrderWalkerState,
    node_stack: Vec<NodeRef>,
    data_accessor: DA,
    _tree: PhantomData<T>,
    _leaf_data: PhantomData<LD>,
    _branch_data: PhantomData<BD>,
}
impl<T, DA, LD, BD> PreOrderLayoutPostOrderWalker<T, DA, LD, BD>
where
    T: LinearTree<LeafData = LD, BranchData = BD, DataAccessor = DA>,
{
    pub fn new(root: Option<NodeRef>, data_accessor: DA) -> Self {
        todo!()
    }
}

impl<T: LinearTree, DA, LD, BD> Walker<T> for PreOrderLayoutPostOrderWalker<T, DA, LD, BD>
where
    DA: DataAccessor<T, LD, BD>,
{
    type Item = DFSPostOrderEvent<T::Tag, LD, BD>;

    fn next(&mut self, ctx: &T) -> Option<Self::Item> {
        todo!()
    }
}
