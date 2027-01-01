use crate::layouts::TreeLayout;
use crate::nested_stack_next::SegmentedStack;
use crate::{LinearTree, PostOrderLayout, PreOrderEvent, TreeNodeRef, WithDescendant};
use std::marker::PhantomData;

enum State {
    Start(TreeNodeRef),
    Current(TreeNodeRef),
    End,
}
/// The walker of the pre-order walk of a tree in the post-order layout.
pub struct PostOrderLayoutPreOrderWalker<T> {
    ns: SegmentedStack<TreeNodeRef, TreeNodeRef>,
    state: State,
    _t: PhantomData<T>,
}
impl<T: WithDescendant> PostOrderLayoutPreOrderWalker<T> {
    /// A walker of the whole tree.
    pub fn new(tree: &T) -> Self {
        if let Some(root) = PostOrderLayout::root(tree) {
            PostOrderLayoutPreOrderWalker {
                ns: Default::default(),
                state: State::Start(root),
                _t: Default::default(),
            }
        } else {
            PostOrderLayoutPreOrderWalker {
                ns: Default::default(),
                state: State::End,
                _t: Default::default(),
            }
        }
    }
    /// A walker of `node` and what is under it.
    pub fn from(tree: &T, node: TreeNodeRef) -> Self {
        PostOrderLayoutPreOrderWalker {
            ns: Default::default(),
            state: State::Start(node),
            _t: Default::default(),
        }
    }
}

impl<T: WithDescendant> PostOrderLayoutPreOrderWalker<T>
{
    /// The walk as an iterator over `tree`.
    pub fn iter<'a>(mut self, tree: &'a T) -> impl Iterator<Item = PreOrderEvent<T::Tag>> + use<'a, T> {
        std::iter::from_fn(move || self.next(tree))
    }

    /// One step of the walk. The walker does not hold the tree: it is given at each step.
    pub fn next(&mut self, ctx: &T) -> Option<PreOrderEvent<T::Tag>> {
        match self.state {
            State::Start(node) => {
                if ctx.is_branch(node) {
                    self.state = State::Current(node);
                } else {
                    self.state = State::End;
                }
                Some(PreOrderEvent {
                    node,
                    tag: ctx.get_tag(node),
                    deep: 0,
                })
            }
            State::Current(current) => {
                if let Some(mut child) = PostOrderLayout::get_unordered_first_child(ctx, current) {
                    self.ns.push_frame(current);
                    self.ns.push(child);
                    while let Some(next_child) = PostOrderLayout::skip(ctx, child) {
                        if PostOrderLayout::is_descendant_of(ctx, next_child, current) {
                            child = next_child;
                            self.ns.push(child);
                        } else {
                            break;
                        }
                    }
                    let first_child = self.ns.pop().unwrap();
                    self.state = State::Current(first_child);
                    Some(PreOrderEvent {
                        node: first_child,
                        tag: ctx.get_tag(first_child),

                        deep: self.ns.frame_len(),
                    })
                } else if let Some(next_sibling) = self.ns.pop() {
                    self.state = State::Current(next_sibling);
                    Some(PreOrderEvent {
                        node: next_sibling,
                        tag: ctx.get_tag(next_sibling),

                        deep: self.ns.frame_len(),
                    })
                } else {
                    while self.ns.discard_frame().is_some() && self.ns.frame_len() > 0 {
                        if let Some(next) = self.ns.pop() {
                            self.state = State::Current(next);
                            return Some(PreOrderEvent {
                                node: next,
                                tag: ctx.get_tag(next),
                                deep: self.ns.frame_len(),
                            });
                        }
                    }
                    self.state = State::End;
                    None
                }
            }
            State::End => None,
        }
    }
}
