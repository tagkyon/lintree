use crate::layouts::TreeLayout;
use crate::nested_stack_next::SegmentedStack;
use crate::{EulerTourEvent, LinearTree, PostOrderLayout, TreeNodeRef, WithDescendant};
use std::marker::PhantomData;

enum State {
    Start(TreeNodeRef),
    NextBranch(TreeNodeRef),
    GoRight,
    End,
}

/// The walker of the euler tour of a tree in the post-order layout.
pub struct PostOrderLayoutEulerTourWalker<T> {
    ns: SegmentedStack<TreeNodeRef, TreeNodeRef>,
    state: State,
    _t: PhantomData<T>,
}
impl<T: WithDescendant> PostOrderLayoutEulerTourWalker<T> {
    /// A walker of the whole tree.
    pub fn new(tree: &T) -> Self {
        if let Some(root) = PostOrderLayout::root(tree) {
            PostOrderLayoutEulerTourWalker {
                ns: Default::default(),
                state: State::Start(root),
                _t: Default::default(),
            }
        } else {
            PostOrderLayoutEulerTourWalker {
                ns: Default::default(),
                state: State::End,
                _t: Default::default(),
            }
        }
    }
    /// A walker of `n` and what is under it. It gives nothing when `n` is not a row of the
    /// tree.
    pub fn from_node(tree: &T, n: TreeNodeRef) -> Self {
        if tree.len() > n.pos() {
            PostOrderLayoutEulerTourWalker {
                ns: Default::default(),
                state: State::Start(n),
                _t: Default::default(),
            }
        } else {
            PostOrderLayoutEulerTourWalker {
                ns: Default::default(),
                state: State::End,
                _t: Default::default(),
            }
        }
    }
}

impl<T: WithDescendant> PostOrderLayoutEulerTourWalker<T>
{
    /// The walk as an iterator over `tree`.
    pub fn iter<'a>(mut self, tree: &'a T) -> impl Iterator<Item = EulerTourEvent<T::Tag>> + use<'a, T> {
        std::iter::from_fn(move || self.next(tree))
    }

    /// One step of the walk. The walker does not hold the tree: it is given at each step.
    pub fn next(&mut self, ctx: &T) -> Option<EulerTourEvent<T::Tag>> {
        match self.state {
            State::Start(node) => {
                if ctx.get_descendants_count(node) > 0 {
                    self.state = State::NextBranch(node);
                    Some(EulerTourEvent::Start {
                        node,
                        tag: ctx.get_tag(node),
                    })
                } else {
                    self.state = State::End;
                    Some(EulerTourEvent::Leaf {
                        node,
                        tag: ctx.get_tag(node),
                    })
                }
            }
            State::NextBranch(current) => {
                let mut child = PostOrderLayout::get_unordered_first_child(ctx, current).unwrap();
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
                if ctx.get_descendants_count(first_child) > 0 {
                    self.state = State::NextBranch(first_child);
                    Some(EulerTourEvent::Start {
                        node: first_child,
                        tag: ctx.get_tag(first_child),
                    })
                } else {
                    self.state = State::GoRight;
                    Some(EulerTourEvent::Leaf {
                        node: first_child,
                        tag: ctx.get_tag(first_child),
                    })
                }
            }
            State::GoRight => {
                if let Some(next_child) = self.ns.pop() {
                    if ctx.get_descendants_count(next_child) > 0 {
                        self.state = State::NextBranch(next_child);
                        Some(EulerTourEvent::Start {
                            node: next_child,
                            tag: ctx.get_tag(next_child),
                        })
                    } else {
                        self.state = State::GoRight;
                        Some(EulerTourEvent::Leaf {
                            node: next_child,
                            tag: ctx.get_tag(next_child),
                        })
                    }
                } else if let Some(end_node) = self.ns.discard_frame() {
                    if self.ns.frame_len() == 0 {
                        self.state = State::End;
                    } else {
                        self.state = State::GoRight;
                    }
                    Some(EulerTourEvent::End {
                        node: end_node,
                        tag: ctx.get_tag(end_node),
                    })
                } else {
                    self.state = State::End;
                    None
                }
            }
            State::End => None,
        }
    }

}
