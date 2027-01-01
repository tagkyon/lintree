use crate::{
    DebuggableTree, LinearTree, PreOrderEvent, TreeDebugger, TreeNodeRef, WalkableTree,
    WithDescendant, WithExtra,
};
use std::fmt::{Debug, Formatter, Write};
use std::marker::PhantomData;
use std::ops::{Deref, Index, Range};
use std::str::FromStr;

/// A tree with the span of each node in a source: where it starts and where it ends.
/// `S` is what holds the spans, a `Vec<[usize; 2]>` or what derefs to something indexed by
/// the row.
#[derive(Clone)]
pub struct GenericSpannedTree<T, S> {
    /// The tree.
    pub inner: T,
    /// The span of each row: `[start, end]`.
    pub spans: S,
}

impl<T: LinearTree, S> LinearTree for GenericSpannedTree<T, S> {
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

impl<T: WithDescendant, S> WithDescendant for GenericSpannedTree<T, S> {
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

impl<T: WalkableTree, S> WalkableTree for GenericSpannedTree<T, S> {
    type Layout = T::Layout;
}
/// A tree whose nodes have a span in a source.
pub trait WithSpans {
    /// The span of a node: `[start, end]`, the end not included.
    fn get_span(&self, node: TreeNodeRef) -> [usize; 2];
    /// The span of a node as a range.
    fn get_span_as_range(&self, node: TreeNodeRef) -> Range<usize>{
        let span = self.get_span(node);
        Range{ start: span[0], end: span[1] }
    }

}
impl<T, S> WithSpans for GenericSpannedTree<T, S>
where
    S: Deref,
    S::Target: Index<usize, Output = [usize; 2]>,
{
    fn get_span(&self, node: TreeNodeRef) -> [usize; 2] {
        self.spans[node.0]
    }
}

impl<T: WithExtra, S> WithExtra for GenericSpannedTree<T, S> {
    fn is_extra(&self, n: TreeNodeRef) -> bool {
        self.inner.is_extra(n)
    }
}

/// The printer of a [`GenericSpannedTree`]: the printer of the tree, and `span: [start,
/// end]` for each node.
pub struct SpannedTreeDebugger<D, T, S> {
    inner: D,
    _tree: PhantomData<T>,
    _spans: PhantomData<S>,
}
impl<D, T, S> TreeDebugger<GenericSpannedTree<T, S>> for SpannedTreeDebugger<D, T, S>
where
    D: TreeDebugger<T>,
    T: WalkableTree,
    S: Deref,
    S::Target: Index<usize, Output = [usize; 2]>,
{
    fn start(tree: &GenericSpannedTree<T, S>) -> Self {
        SpannedTreeDebugger {
            inner: D::start(&tree.inner),
            _tree: Default::default(),
            _spans: Default::default(),
        }
    }

    fn filter(&self, tree: &GenericSpannedTree<T, S>, evt: &PreOrderEvent<T::Tag>) -> bool {
        self.inner.filter(&tree.inner, evt)
    }

    fn pad(
        &mut self,
        f: &mut Formatter<'_>,
        evt: &PreOrderEvent<T::Tag>,
        tree: &GenericSpannedTree<T, S>,
        space: usize,
    ) -> std::fmt::Result {
        self.inner.pad(f, evt, &tree.inner, space)
    }

    fn debug_field(
        &mut self,
        f: &mut Formatter<'_>,
        evt: &PreOrderEvent<T::Tag>,
        tree: &GenericSpannedTree<T, S>,
        field_name: &str,
    ) -> std::fmt::Result {
        self.inner.debug_field(f, evt, &tree.inner, field_name)
    }

    fn debug_node(
        &mut self,
        f: &mut Formatter<'_>,
        evt: PreOrderEvent<T::Tag>,
        tree: &GenericSpannedTree<T, S>,
    ) -> std::fmt::Result {
        self.inner.debug_node(f, evt, &tree.inner)?;
        self.inner.debug_field(f, &evt, &tree.inner, "span")?;
        let span = tree.spans[evt.node.pos()];
        f.write_char('[')?;
        core::fmt::Display::fmt(&span[0], f)?;
        f.write_char(',')?;
        f.write_char(' ')?;
        core::fmt::Display::fmt(&span[1], f)?;
        f.write_char(']')

    }
}
impl<T: DebuggableTree, S> DebuggableTree for GenericSpannedTree<T, S>
where
    S: Deref,
    S::Target: Index<usize, Output = [usize; 2]>,
{
    type Debugger = SpannedTreeDebugger<T::Debugger, T, S>;
}

/// A tree with its spans in a `Vec`.
pub type SpannedTree<T> = GenericSpannedTree<T, Vec<[usize; 2]>>;

/// A tree that can work out the span of each of its nodes. With it and `FromStr`, a
/// [`SpannedTree`] is parsed from a source.
pub trait ComputedSpans {
    /// The span of each row.
    fn compute_spans(&self) -> Vec<[usize; 2]>;
}

impl<T: FromStr + ComputedSpans> FromStr for SpannedTree<T> {
    type Err = T::Err;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = T::from_str(s)?;
        let spans = inner.compute_spans();
        Ok(SpannedTree { inner, spans })
    }
}
