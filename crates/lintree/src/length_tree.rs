use crate::{
    DebuggableTree, LinearTree, PostOrderEvent, PreOrderEvent, TreeDebugger, TreeNodeRef,
    WalkableTree, WithDescendant,
};
use std::fmt;
use std::fmt::{Debug, Formatter, Write};
use std::marker::PhantomData;
use std::ops::{Deref, Index, Range};

//contain the length of each node in the source file
/// A tree with the length of each node in a source. The spans are worked out from the
/// lengths: a leaf starts where the leaf before it ends, and a branch starts where its
/// first child starts.
///
/// `L` is what holds the lengths, a `Vec<usize>` or what derefs to something indexed by the
/// row.
pub struct LengthTree<L, T> {
    /// The tree.
    pub inner: T,
    /// The length of each row. The length of a branch is the whole length it covers.
    pub lens: L,
}

impl<L, T: LinearTree> LinearTree for LengthTree<L, T> {
    type Tag = T::Tag;

    fn len(&self) -> usize {
        self.inner.len()
    }

    fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    fn get_tag(&self, n: TreeNodeRef) -> Self::Tag {
        self.inner.get_tag(n)
    }

    fn get_child_count(&self, n: TreeNodeRef) -> usize {
        self.inner.get_child_count(n)
    }
}

impl<L, T: WithDescendant> WithDescendant for LengthTree<L, T> {
    fn get_descendants_count(&self, n: TreeNodeRef) -> usize {
        self.inner.get_descendants_count(n)
    }

    fn root(&self) -> Option<TreeNodeRef> {
        self.inner.root()
    }

    fn is_root(&self, n: TreeNodeRef) -> bool {
        self.inner.is_root(n)
    }

    fn get_descendant_range(&self, n: TreeNodeRef) -> Option<Range<TreeNodeRef>> {
        self.inner.get_descendant_range(n)
    }
}

impl<L, T: WalkableTree> WalkableTree for LengthTree<L, T> {
    type Layout = T::Layout;
}
/// The post-order walk of a [`LengthTree`] that also knows the span of the node it just
/// gave. Made by [`LengthTree::spanned_post_order_walker`].
pub struct SpannedDFSPostOrderWalker<W, L, T> {
    w: W,
    start: usize,
    start_stack: Vec<usize>,
    current_span: [usize; 2],
    _l: PhantomData<L>,
    _t: PhantomData<T>,
}

impl<W, L, T> SpannedDFSPostOrderWalker<W, L, T> {
    /// The span of the node the last step gave: `[start, end]`.
    pub fn get_current_span(&self) -> [usize; 2] {
        self.current_span
    }
}
impl<L, T: WalkableTree, W> SpannedDFSPostOrderWalker<W, L, T>
where
    W: Iterator<Item = PostOrderEvent<T::Tag>>,
    L: Deref,
    L::Target: Index<usize, Output = usize>,
{
    /// One step of the walk. The span of the node it returns is in `get_current_span`.
    pub fn next(&mut self, ctx: &LengthTree<L, T>) -> Option<PostOrderEvent<T::Tag>> {
        match self.w.next() {
            Some(PostOrderEvent::Leaf { tag, node, .. }) => {
                let start = self.start;
                let len = ctx.lens[node.pos()];
                let end = start + len;
                self.start_stack.push(start);
                self.start = end;
                self.current_span = [start, end];
                Some(PostOrderEvent::Leaf { node, tag })
            }
            Some(PostOrderEvent::Branch {
                tag,
                node,
                child_count,
                ..
            }) => {
                let mut start: usize = 0;
                for _ in 0..child_count {
                    start = Option::unwrap(self.start_stack.pop());
                }
                let len = ctx.lens[node.pos()];
                let end = start + len;
                self.start_stack.push(start);
                self.current_span = [start, end];
                Some(PostOrderEvent::Branch {
                    node,
                    tag,
                    child_count,
                })
            }
            None => None,
        }
    }
}
impl<L, T: WalkableTree> LengthTree<L, T>
where
    L: Deref,
    L::Target: Index<usize, Output = usize>,
{
    /// The post-order walk, with the span of each node.
    pub fn spanned_post_order_walker(
        &self,
    ) -> SpannedDFSPostOrderWalker<
        impl Iterator<Item = PostOrderEvent<T::Tag>> + '_,
        L,
        T,
    > {
        SpannedDFSPostOrderWalker {
            w: self.post_order_walker(),
            start: 0,
            start_stack: vec![],
            current_span: [0, 0],
            _l: Default::default(),
            _t: Default::default(),
        }
    }
}
impl<L, T> LengthTree<L, T> {
    /// The span of each row.
    pub fn get_spans(&self) -> Vec<[usize; 2]>
    where
        L: Deref,
        L::Target: Index<usize, Output = usize>,
        T: WalkableTree,
    {
        let mut result: Vec<[usize; 2]> = Vec::new();
        let mut walker = self.spanned_post_order_walker();
        while let Some(_) = walker.next(&self) {
            result.push(walker.get_current_span())
        }
        result
    }
}
/// The printer of a [`LengthTree`]: the printer of the tree, and the span of each node.
pub struct SpannedTreeDebugger<L, T, D> {
    _l: PhantomData<L>,
    _t: PhantomData<T>,
    spans: Vec<Range<usize>>,
    inner: D,
}
impl<L, T: DebuggableTree> TreeDebugger<LengthTree<L, T>> for SpannedTreeDebugger<L, T, T::Debugger>
where
    L: Deref,
    L::Target: Index<usize, Output = usize>,
{
    fn start(tree: &LengthTree<L, T>) -> Self {
        let mut spans: Vec<Range<usize>> = Vec::with_capacity(tree.len());
        let mut w = tree.spanned_post_order_walker();
        while let Some(_) = w.next(tree) {
            let span = w.get_current_span();
            spans.push(span[0]..span[1])
        }

        SpannedTreeDebugger {
            _l: Default::default(),
            _t: Default::default(),
            inner: T::Debugger::start(&tree.inner),
            spans,
        }
    }


    fn debug_node(
        &mut self,
        f: &mut Formatter<'_>,
        evt: PreOrderEvent<T::Tag>,
        tree: &LengthTree<L, T>,
    ) -> fmt::Result {
        self.inner.debug_node(f, evt, &tree.inner)?;
        f.write_char(' ')?;
        Debug::fmt(&self.spans[evt.node.pos()], f)
    }
}

impl<L, T: DebuggableTree> DebuggableTree for LengthTree<L, T>
where
    L: Deref,
    L::Target: Index<usize, Output = usize>,
{
    type Debugger = SpannedTreeDebugger<L, T, T::Debugger>;
}
