mod char_index;
pub mod free_list;
mod grapheme_index;
pub mod layouts;
mod length_tree;
mod nested_stack_next;
mod parent_walker;
pub mod pretty_debugger;
mod segmented_len;
mod spanned_tree;
mod unordered_children_walker;
pub mod visual_queries;
pub mod segmented_stack_beyond;

use crate::layouts::TreeLayout;
pub use crate::parent_walker::AncestorsWalker;
pub use crate::unordered_children_walker::UnorderedChildrenWalker;
pub use layouts::post_order::PostOrderLayout;
pub use length_tree::LengthTree;
pub use nested_stack_next::SegmentedStack;
pub use spanned_tree::{ComputedSpans, GenericSpannedTree, SpannedTree, WithSpans};

use std::cmp::Ordering;
use std::fmt;
use std::fmt::{Debug, Formatter, Write};
use std::hash::Hash;
use std::marker::PhantomData;
use std::ops::Range;
#[derive(Debug, Copy, Clone, PartialOrd, PartialEq, Eq, Ord, Hash, Default)]
pub struct TreeNodeRef(pub usize);
pub use layouts::post_order::cursor::PostOrderLayoutDfsCursor;
#[derive(Debug)]
pub enum NodeKind {
    Branch,
    Leaf,
}
impl TreeNodeRef {
    #[inline(always)]
    pub fn new(pos: usize) -> Self {
        TreeNodeRef(pos)
    }
    #[inline(always)]
    pub fn pos(&self) -> usize {
        self.0
    }
}
pub struct FilterNodesByTag<T, F> {
    f: F,
    _t: PhantomData<T>,
    pos: usize,
}

impl<T: LinearTree, F> FilterNodesByTag<T, F>
where
    F: FnMut(T::Tag) -> bool,
{
    /// Every node whose tag passes `f`, in the order of the array.
    pub fn new(f: F) -> Self {
        FilterNodesByTag {
            f,
            _t: Default::default(),
            pos: 0,
        }
    }

    /// The walk as an iterator over `tree`.
    pub fn iter<'a>(mut self, tree: &'a T) -> impl Iterator<Item = TreeNodeRef> + use<'a, T, F> {
        std::iter::from_fn(move || self.next(tree))
    }

    /// One step of the walk. The walker does not hold the tree: it is given at each step.
    pub fn next(&mut self, ctx: &T) -> Option<TreeNodeRef> {
        loop {
            if self.pos >= ctx.len() {
                return None;
            } else {
                let current_node = TreeNodeRef(self.pos);
                self.pos += 1;
                let current_tag = ctx.get_tag(current_node);
                if (self.f)(current_tag) {
                    return Some(current_node);
                }
            }
        }
    }
}
pub trait LinearTree: Sized {
    type Tag: Copy + Debug + Eq + Hash + Ord;

    fn len(&self) -> usize;
    fn is_empty(&self) -> bool;
    fn get_tag(&self, n: TreeNodeRef) -> Self::Tag;
    fn get_child_count(&self, n: TreeNodeRef) -> usize;
    fn is_branch(&self, node: TreeNodeRef) -> bool {
        self.get_child_count(node) > 0
    }
    fn is_leaf(&self, node: TreeNodeRef) -> bool {
        self.get_child_count(node) == 0
    }
    fn filter_nodes_by_tag<F: FnMut(Self::Tag) -> bool>(
        &self,
        f: F,
    ) -> impl Iterator<Item = TreeNodeRef> {
        FilterNodesByTag::new(f).iter(self)
    }
    fn node_kind(&self, node: TreeNodeRef) -> NodeKind {
        if self.get_child_count(node) > 0 {
            NodeKind::Branch
        } else {
            NodeKind::Leaf
        }
    }
}
impl<'s, T> LinearTree for (&'s [T], &'s [usize])
where
    T: Copy + Debug + Eq + Hash + Ord,
{
    type Tag = T;

    fn len(&self) -> usize {
        self.0.len()
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn get_tag(&self, n: TreeNodeRef) -> Self::Tag {
        self.0[n.0]
    }

    fn get_child_count(&self, n: TreeNodeRef) -> usize {
        self.1[n.0]
    }
}

//(tag, children, descendants)
impl<'s, T> LinearTree for (&'s [T], &'s [usize], &'s [usize])
where
    T: Copy + Debug + Eq + Hash + Ord,
{
    type Tag = T;

    fn len(&self) -> usize {
        self.0.len()
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn get_tag(&self, n: TreeNodeRef) -> Self::Tag {
        self.0[n.0]
    }

    fn get_child_count(&self, n: TreeNodeRef) -> usize {
        self.1[n.0]
    }
}

pub struct TemporalTreePostOrder<'s, T> {
    pub tags: &'s [T],
    pub children: &'s [usize],
    pub descendants: &'s [usize],
}
impl<'s, T> LinearTree for TemporalTreePostOrder<'s, T>
where
    T: Copy + Debug + Eq + Hash + Ord,
{
    type Tag = T;

    fn len(&self) -> usize {
        self.tags.len()
    }

    fn is_empty(&self) -> bool {
        self.tags.is_empty()
    }

    fn get_tag(&self, n: TreeNodeRef) -> Self::Tag {
        self.tags[n.0]
    }

    fn get_child_count(&self, n: TreeNodeRef) -> usize {
        self.children[n.0]
    }
}

impl<'s, T> WithDescendant for TemporalTreePostOrder<'s, T>
where
    T: Copy + Debug + Eq + Hash + Ord,
{
    fn get_descendants_count(&self, n: TreeNodeRef) -> usize {
        self.descendants[n.0]
    }

    fn root(&self) -> Option<TreeNodeRef> {
        if self.is_empty() {
            None
        } else {
            Some(TreeNodeRef::new(
                self.descendants[self.descendants.len() - 1],
            ))
        }
    }

    fn is_root(&self, n: TreeNodeRef) -> bool {
        (self.descendants.len() - 1) == n.0
    }

    fn get_descendant_range(&self, n: TreeNodeRef) -> Option<Range<TreeNodeRef>> {
        let d = self.get_descendants_count(n);
        if d > 0 {
            Some(Range {
                start: TreeNodeRef::new(n.pos() - d),
                end: n,
            })
        } else {
            None
        }
    }
}
impl<'s, T> WalkableTree for TemporalTreePostOrder<'s, T>
where
    T: Copy + Debug + Eq + Hash + Ord,
{
    type Layout = PostOrderLayout;
}
impl<T: LinearTree> LinearTree for &T {
    type Tag = T::Tag;

    fn len(&self) -> usize {
        (*self).len()
    }

    fn is_empty(&self) -> bool {
        (*self).is_empty()
    }

    fn get_tag(&self, n: TreeNodeRef) -> Self::Tag {
        (*self).get_tag(n)
    }

    fn get_child_count(&self, n: TreeNodeRef) -> usize {
        (*self).get_child_count(n)
    }
}

impl<T: WithDescendant> WithDescendant for &T {
    fn get_descendants_count(&self, n: TreeNodeRef) -> usize {
        (*self).get_descendants_count(n)
    }

    fn root(&self) -> Option<TreeNodeRef> {
        (*self).root()
    }

    fn is_root(&self, n: TreeNodeRef) -> bool {
        (*self).is_root(n)
    }

    fn get_descendant_range(&self, n: TreeNodeRef) -> Option<Range<TreeNodeRef>> {
        (*self).get_descendant_range(n)
    }
}

impl<T: WalkableTree> WalkableTree for &T {
    type Layout = T::Layout;
}
pub trait WithDescendant: LinearTree {
    fn get_descendants_count(&self, n: TreeNodeRef) -> usize;
    fn root(&self) -> Option<TreeNodeRef>;
    fn is_root(&self, n: TreeNodeRef) -> bool;
    fn get_descendant_range(&self, n: TreeNodeRef) -> Option<Range<TreeNodeRef>>;
    fn get_descendant_range_usize(&self, n: TreeNodeRef) -> Option<Range<usize>> {
        PostOrderLayout::get_descendant_range(self, n).map(|x| x.start.0..x.end.0)
    }
    #[inline(always)]
    fn is_descendant_of(&self, target: TreeNodeRef, from_ancestor: TreeNodeRef) -> bool {
        self.get_descendant_range(from_ancestor)
            .map(|x| x.contains(&target))
            .unwrap_or_default()
    }
}

pub trait WithDescendantNext: LinearTree {
    fn get_descendants_count(&self, n: TreeNodeRef) -> usize;
    fn get_descendant_range(&self, n: TreeNodeRef) -> Option<Range<TreeNodeRef>>;
    fn skip(&self, n: TreeNodeRef) -> Option<TreeNodeRef>;
    #[inline(always)]
    fn is_descendant_of(&self, target: TreeNodeRef, from_ancestor: TreeNodeRef) -> bool {
        self.get_descendant_range(from_ancestor)
            .map(|x| x.contains(&target))
            .unwrap_or_default()
    }
}

/// node tagged as skippable in all the walks
pub trait WithExtra: LinearTree {
    fn is_extra(&self, n: TreeNodeRef) -> bool;
    fn maybe_unit(&self, n: TreeNodeRef) -> Option<TreeNodeRef>
    where
        Self: WalkableTree,
    {
        let mut iter = self
            .unordered_children_walker(n)
            .filter(|node| !self.is_extra(*node));
        let result = iter.next();
        if iter.next().is_some() {
            None
        } else {
            result
        }
    }
}

impl<T> WithExtra for &T
where
    T: WithExtra,
{
    fn is_extra(&self, n: TreeNodeRef) -> bool {
        (*self).is_extra(n)
    }
}

pub trait Cst: LinearTree {
    fn get_source_len(&self, n: TreeNodeRef) -> usize;
}
#[derive(Debug)]
pub enum PostOrderEvent<Tag> {
    Leaf {
        node: TreeNodeRef,
        tag: Tag,
    },
    Branch {
        node: TreeNodeRef,
        tag: Tag,
        child_count: usize,
    },
}
impl<Tag> PostOrderEvent<Tag> {
    pub fn node(&self) -> TreeNodeRef {
        match self {
            PostOrderEvent::Leaf { node, .. } => *node,
            PostOrderEvent::Branch { node, .. } => *node,
        }
    }
}
#[derive(Copy, Clone, Debug)]
pub struct PreOrderEvent<Tag> {
    pub node: TreeNodeRef,
    pub tag: Tag,
    pub deep: usize,
}

#[derive(Copy, Clone, Debug)]
pub enum EulerTourEvent<Tag> {
    Start { node: TreeNodeRef, tag: Tag },
    Leaf { node: TreeNodeRef, tag: Tag },
    End { node: TreeNodeRef, tag: Tag },
}

impl<Tag> EulerTourEvent<Tag> {
    pub fn node(&self) -> TreeNodeRef {
        match self {
            EulerTourEvent::Start { node, .. } => *node,
            EulerTourEvent::Leaf { node, .. } => *node,
            EulerTourEvent::End { node, .. } => *node,
        }
    }
}

pub trait WalkableTree: WithDescendant {
    type Layout: Clone + Debug + Sized + TreeLayout;
    fn construction_order_cmp(&self, left: TreeNodeRef, right: TreeNodeRef) -> Ordering {
        Self::Layout::construction_order_cmp(self, left, right)
    }
    #[inline(always)]
    fn could_next_skip_or_child_be_ancestor_of(
        &self,
        current_node: TreeNodeRef,
        potential_descendant: TreeNodeRef,
    ) -> bool {
        Self::Layout::could_next_skip_or_child_be_ancestor_of(
            self,
            current_node,
            potential_descendant,
        )
    }
    #[inline(always)]
    fn post_order_walker(&self) -> impl Iterator<Item = PostOrderEvent<Self::Tag>>
    where
        Self: Sized,
    {
        Self::Layout::post_order_walker(self)
    }
    #[inline(always)]
    fn pre_order_walker(&self) -> impl Iterator<Item = PreOrderEvent<Self::Tag>>
    where
        Self: Sized,
    {
        Self::Layout::pre_order_walker(self)
    }
    #[inline(always)]
    fn pre_order_walker_from(
        &self,
        node: TreeNodeRef,
    ) -> impl Iterator<Item = PreOrderEvent<Self::Tag>>
    where
        Self: Sized,
    {
        Self::Layout::pre_order_walker_from(self, node)
    }
    #[inline(always)]
    fn euler_tour(&self) -> impl Iterator<Item = EulerTourEvent<Self::Tag>>
    where
        Self: Sized,
    {
        Self::Layout::euler_tour(self)
    }

    #[inline(always)]
    fn euler_tour_with_filter<F: FnMut(&Self, TreeNodeRef) -> bool>(
        &self,
        filter: F,
    ) -> impl Iterator<Item = EulerTourEvent<Self::Tag>>
    where
        Self: Sized,
    {
        Self::Layout::euler_tour_with_filter(self, filter)
    }

    #[inline(always)]
    fn euler_tour_from(&self, n: TreeNodeRef) -> impl Iterator<Item = EulerTourEvent<Self::Tag>>
    where
        Self: Sized,
    {
        Self::Layout::euler_tour_from(self, n)
    }
    /*fn post_order_walker_from(
        &self,
        n: TreeNodeRef,
    ) -> PostOrderHelper<Self, <Self::Layout as TreeLayout<Self>>::PostOrderWalker>
    where
        Self: Sized,
    {
        PostOrderHelper::new(Self::Layout::post_order_walker_from(self, n))
    }*/

    /* fn unordered_children_walker(
        &self,
        n: TreeNodeRef,
    ) -> UnorderedChildrenWalker<Self, Self::Layout>
    where
        Self: Sized,
    {
        UnorderedChildrenWalker::new(self, n).unwrap()
    }*/
    #[inline(always)]
    fn get_unordered_first_child(&self, n: TreeNodeRef) -> Option<TreeNodeRef> {
        Self::Layout::get_unordered_first_child(self, n)
    }

    #[inline(always)]
    fn skip(&self, n: TreeNodeRef) -> Option<TreeNodeRef> {
        Self::Layout::skip(self, n)
    }

    #[inline(always)]
    fn skip_reverse_walker(
        &self,
        source: TreeNodeRef,
        node_cound: usize,
    ) -> impl Iterator<Item = TreeNodeRef> {
        Self::Layout::skip_reverse_walker(self, source, node_cound)
    }
    /*fn walk_trace_walker(
        &self,
        n: TreeNodeRef,
    ) -> <Self::Layout as TreeLayout<Self>>::WalkTraceWalker {
        Self::Layout::walk_trace_walker(self, n)
    }*/
    #[inline(always)]
    fn ancestors_walker(&self, n: TreeNodeRef) -> Option<impl Iterator<Item = TreeNodeRef>>
    where
        Self: Sized,
    {
        AncestorsWalker::new(n, self).map(|walker| walker.iter(self))
    }

    #[inline(always)]
    fn ancestors_walker_start_from_ancestor(
        &self,
        n: TreeNodeRef,
        ancestor: TreeNodeRef,
    ) -> Option<impl Iterator<Item = TreeNodeRef>>
    where
        Self: Sized,
    {
        AncestorsWalker::start_from(ancestor, n, self).map(|walker| walker.iter(self))
    }

    #[inline(always)]
    fn unordered_children_walker(&self, n: TreeNodeRef) -> impl Iterator<Item = TreeNodeRef> {
        UnorderedChildrenWalker::new(self, n).iter(self)
    }

    #[inline(always)]
    fn is_child_of(&self, target: TreeNodeRef, parent: TreeNodeRef) -> bool {
        self.ancestors_walker(target)
            .into_iter()
            .flatten()
            .last()
            .map(|x| x == parent)
            .unwrap_or_default()
    }
    //Adjacent siblings – meaning they are next to each other in the sibling list/order.
    //todo: implement this in the layout to make it simpler, because currently it use layout detention based if the skip rerutn a bigger or a lesser node
    #[inline(always)]
    fn is_next_sibling(&self, node: TreeNodeRef, next: TreeNodeRef) -> bool {
        if self.is_sibling_of(node, next) {
            if let Some(n) = self.skip(node) {
                if n > node {
                    n == next
                } else {
                    self.skip(next).map(|x| x == node).unwrap_or_default()
                }
            } else {
                self.skip(next).map(|x| x == node).unwrap_or_default()
            }
        } else {
            false
        }
    }
    fn is_sibling_of(&self, target: TreeNodeRef, other: TreeNodeRef) -> bool {
        if let Some(left) = self.ancestors_walker(target).into_iter().flatten().last() {
            if let Some(right) = self.ancestors_walker(other).into_iter().flatten().last() {
                left == right
            } else {
                false
            }
        } else {
            false
        }
    }
    fn lca(&self, left: TreeNodeRef, right: TreeNodeRef) -> TreeNodeRef {
        Self::Layout::lca(self, left, right)
    }
}

pub trait TreeDebugger<T: LinearTree> {
    fn start(tree: &T) -> Self;
    fn filter(&self, tree: &T, evt: &PreOrderEvent<T::Tag>) -> bool {
        true
    }
    fn pad(
        &mut self,
        f: &mut Formatter<'_>,
        evt: &PreOrderEvent<T::Tag>,
        tree: &T,
        space: usize,
    ) -> fmt::Result {
        for _ in 0..(evt.deep + space) {
            f.write_char(' ')?;
        }
        Ok(())
    }
    fn debug_field(
        &mut self,
        f: &mut Formatter<'_>,
        evt: &PreOrderEvent<T::Tag>,
        tree: &T,
        field_name: &str,
    ) -> fmt::Result {
        self.pad(f, evt, tree, 1)?;
        f.write_str(field_name)?;
        f.write_char(':')?;
        f.write_char(' ')
    }
    fn debug_node(
        &mut self,
        f: &mut Formatter<'_>,
        evt: PreOrderEvent<T::Tag>,
        tree: &T,
    ) -> fmt::Result;
}

pub struct DebugTree<'s, T, TD> {
    tree: &'s T,
    node: Option<TreeNodeRef>,
    _td: PhantomData<TD>,
}
impl<'s, T, TD> DebugTree<'s, T, TD> {
    pub fn new(tree: &'s T) -> Self {
        DebugTree {
            tree,
            node: None,
            _td: Default::default(),
        }
    }
}
impl<'s, T, TD> Debug for DebugTree<'s, T, TD>
where
    T: WalkableTree,
    TD: TreeDebugger<T>,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let mut debugger = TD::start(self.tree);
        if let Some(node) = self.node {
            let mut counter = 0;
            for (_, event) in self
                .tree
                .pre_order_walker_from(node)
                .enumerate()
            {
                if !debugger.filter(self.tree, &event) {
                    continue;
                }
                if counter != 0 {
                    f.write_char('\n')?;
                }
                debugger.debug_node(f, event, self.tree)?;
                counter += 1;
            }
        } else {
            let mut counter = 0;
            for (_, event) in self
                .tree
                .pre_order_walker()
                .enumerate()
            {
                if !debugger.filter(self.tree, &event) {
                    continue;
                }
                if counter != 0 {
                    f.write_char('\n')?;
                }
                debugger.debug_node(f, event, self.tree)?;
                counter += 1;
            }
        }

        Ok(())
    }
}

pub trait DebuggableTree: WalkableTree {
    type Debugger: TreeDebugger<Self>;
    fn get_debugger(&self) -> DebugTree<Self, Self::Debugger> {
        DebugTree {
            tree: self,
            node: None,
            _td: Default::default(),
        }
    }
    fn get_debugger_at(&self, node: TreeNodeRef) -> DebugTree<Self, Self::Debugger> {
        DebugTree {
            tree: self,
            node: Some(node),
            _td: Default::default(),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(4, 4);
    }
}
