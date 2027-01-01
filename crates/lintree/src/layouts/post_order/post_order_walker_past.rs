
use std::marker::PhantomData;
use walker_traits::Walker;
use crate::{DataAccessor, DFSPostOrderEvent, LinearTree, TreeLayout};
use crate::layouts::post_order::PostOrderLayout;
use crate::node_ref::NodeRef;

#[derive(Debug, Copy, Clone)]
enum PostOrderNaturalWalkerState {
    UnStarted,
    Continue,
    Completed,
}

pub struct PostOrderLayoutNaturalWalker<T, DA, LD, BD> {
    root: Option<NodeRef>,
    state: PostOrderNaturalWalkerState,
    node_stack: Vec<NodeRef>,
    data_accessor: DA,
    _tree: PhantomData<T>,
    _leaf_data: PhantomData<LD>,
    _branch_data: PhantomData<BD>,
}
impl<T, DA, LD, BD> PostOrderLayoutNaturalWalker<T, DA, LD, BD>
where
    T: LinearTree<LeafData = LD, BranchData = BD, DataAccessor = DA>,
{
    pub fn new(root: Option<NodeRef>, data_accessor: DA) -> Self {
        PostOrderLayoutNaturalWalker {
            root,
            state: PostOrderNaturalWalkerState::UnStarted,
            node_stack: Vec::new(),
            data_accessor,
            _tree: Default::default(),
            _leaf_data: Default::default(),
            _branch_data: Default::default(),
        }
    }
}

impl<T: LinearTree, DA, LD, BD> Walker<T> for PostOrderLayoutNaturalWalker<T, DA, LD, BD>
where
    DA: DataAccessor<T, LD, BD>,
{
    type Item = DFSPostOrderEvent<T::Tag, LD, BD>;

    fn next(&mut self, ctx: &T) -> Option<Self::Item> {
        match self.state {
            PostOrderNaturalWalkerState::UnStarted => {
                if let Some(r) = self.root.or_else(|| PostOrderLayout::root(ctx)) {
                    let d = ctx.get_descendants_count(r).unwrap();
                    let first = NodeRef::new(r.pos() - d.get());
                    if first.pos() != 0 {
                        for el in 0..first.pos() {
                            self.data_accessor
                                .next(ctx.get_tag_unwrapped(NodeRef::new(el)));
                        }
                    }
                    self.data_accessor.next(ctx.get_tag_unwrapped(first));

                    self.node_stack.push(first);
                    self.root = Some(r);
                    self.state = PostOrderNaturalWalkerState::Continue;
                    Some(DFSPostOrderEvent::Leaf {
                        data: self.data_accessor.get_leaf_data(ctx).unwrap(),
                        node: first,
                        tag: ctx.get_tag_unwrapped(first),
                    })
                } else {
                    self.state = PostOrderNaturalWalkerState::Completed;
                    None
                }
            }
            PostOrderNaturalWalkerState::Continue => {
                let last_emitted = self.node_stack.last().copied().unwrap();
                let next = last_emitted.next();
                if let Some(range) = PostOrderLayout::get_descendant_range(ctx, next) {
                    //pop every descendant
                    let mut counter = 0;
                    while let Some(node) = self.node_stack.pop() {
                        if range.contains(&node) {
                            counter += 1;
                        } else {
                            self.node_stack.push(node);
                            break;
                        }
                    }
                    if next == self.root.unwrap() {
                        self.state = PostOrderNaturalWalkerState::Completed;
                        self.data_accessor.next(ctx.get_tag_unwrapped(next));
                        Some(DFSPostOrderEvent::Branch {
                            data: self.data_accessor.get_branch_data(ctx).unwrap(),
                            node: next,
                            tag: ctx.get_tag_unwrapped(next),
                            child_count: counter,
                        })
                    } else {
                        self.node_stack.push(next);
                        self.state = PostOrderNaturalWalkerState::Continue;
                        self.data_accessor.next(ctx.get_tag_unwrapped(next));

                        Some(DFSPostOrderEvent::Branch {
                            data: self.data_accessor.get_branch_data(ctx).unwrap(),
                            node: next,
                            tag: ctx.get_tag_unwrapped(next),
                            child_count: counter,
                        })
                    }
                } else {
                    self.data_accessor.next(ctx.get_tag_unwrapped(next));
                    self.node_stack.push(next);
                    Some(DFSPostOrderEvent::Leaf {
                        data: self.data_accessor.get_leaf_data(ctx).unwrap(),
                        node: next,
                        tag: ctx.get_tag_unwrapped(next),
                    })
                }
            }

            PostOrderNaturalWalkerState::Completed => None,
        }
    }
}
