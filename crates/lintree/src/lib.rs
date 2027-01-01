//! A protocol for trees stored as flat arrays.
//!
//! lintree does not give you a tree type. **You keep your own type**, with your own storage
//! and your own tags, and say a few things about its rows. In return you get the walks and
//! the queries, already written.
//!
//! # The post-order layout
//!
//! A tree is rows, and a node is the number of its row ([`TreeNodeRef`]). A branch comes
//! after its children, and the root is the last row. The tree `a(b(d, e), c)`:
//!
//! ```text
//! row          0  1  2  3  4
//! tag          d  e  b  c  a
//! children     0  0  2  0  2
//! descendants  0  0  2  0  4
//! ```
//!
//! The nodes under a row are the rows right before it, so "is this under that" is a
//! comparison of two numbers, and no link is stored.
//!
//! # What a type says, and what it gets
//!
//! | A type implements | It says | It gets |
//! | --- | --- | --- |
//! | [`LinearTree`] | how many rows, the tag of a row, how many children | the nodes of a tag |
//! | [`WithDescendant`] | how many descendants a row has | the range of a subtree, whether a node is under another |
//! | [`WalkableTree`] | its layout ([`PostOrderLayout`]) | the walks (post-order, pre-order, euler tour, children, ancestors), child, sibling, and the least common ancestor |
//! | [`WithExtra`] | which rows are extras (a space, a comment) | the one child that is no extra, the printer without extras |
//! | [`DebuggableTree`] | its printer | `{:?}` of the tree |
//!
//! ```
//! use lintree::layouts::TreeLayout;
//! use lintree::pretty_debugger::PrettyDebugger;
//! use lintree::{DebuggableTree, LinearTree, PostOrderLayout, TreeNodeRef, WalkableTree, WithDescendant};
//! use std::ops::Range;
//!
//! // a type of your own: three columns
//! struct Tree {
//!     tags: Vec<char>,
//!     children: Vec<usize>,
//!     descendants: Vec<usize>,
//! }
//!
//! impl LinearTree for Tree {
//!     type Tag = char;
//!     fn len(&self) -> usize { self.tags.len() }
//!     fn is_empty(&self) -> bool { self.tags.is_empty() }
//!     fn get_tag(&self, n: TreeNodeRef) -> char { self.tags[n.0] }
//!     fn get_child_count(&self, n: TreeNodeRef) -> usize { self.children[n.0] }
//! }
//!
//! impl WithDescendant for Tree {
//!     fn get_descendants_count(&self, n: TreeNodeRef) -> usize { self.descendants[n.0] }
//!     fn root(&self) -> Option<TreeNodeRef> { PostOrderLayout::root(self) }
//!     fn is_root(&self, n: TreeNodeRef) -> bool { PostOrderLayout::is_root(self, n) }
//!     fn get_descendant_range(&self, n: TreeNodeRef) -> Option<Range<TreeNodeRef>> {
//!         PostOrderLayout::get_descendant_range(self, n)
//!     }
//! }
//!
//! impl WalkableTree for Tree {
//!     type Layout = PostOrderLayout;
//! }
//!
//! impl DebuggableTree for Tree {
//!     type Debugger = PrettyDebugger<Self>;
//! }
//!
//! // a(b(d, e), c)
//! let tree = Tree {
//!     tags: vec!['d', 'e', 'b', 'c', 'a'],
//!     children: vec![0, 0, 2, 0, 2],
//!     descendants: vec![0, 0, 2, 0, 4],
//! };
//! let (d, e, b, c) = (TreeNodeRef(0), TreeNodeRef(1), TreeNodeRef(2), TreeNodeRef(3));
//!
//! assert_eq!(tree.get_tag(tree.lca(d, e)), 'b');
//! assert_eq!(tree.get_tag(tree.lca(e, c)), 'a');
//! assert!(tree.is_descendant_of(d, b));
//! assert!(tree.is_child_of(d, b));
//!
//! let pre_order: String = tree.pre_order_walker().map(|event| event.tag).collect();
//! assert_eq!(pre_order, "abdec");
//!
//! let above_e: Vec<char> = tree.ancestors_walker(e).into_iter().flatten().map(|n| tree.get_tag(n)).collect();
//! assert_eq!(above_e, ['a', 'b']);
//!
//! println!("{:?}", tree.get_debugger());
//! ```
//!
//! # Walks and walkers
//!
//! A walk of a tree is an `Iterator`. Behind each walk is a walker: a struct that keeps only
//! where it is and does not borrow the tree. It is stepped by hand with `next(&tree)`, so
//! it can be stored, or made into the iterator with `iter(&tree)`. The walkers are in
//! [`layouts::post_order`], with [`AncestorsWalker`] and [`UnorderedChildrenWalker`] here.
//! [`PostOrderLayoutDfsCursor`] goes down, right and up, one move at a time.
//!
//! # More
//!
//! - A tree with the place of each node in a source: [`LengthTree`] (lengths) and
//!   [`GenericSpannedTree`] (spans).
//! - The printer: [`pretty_debugger`].
//! - The feature `visual_queries`, off by default: the node right above or below an offset
//!   of a source, for tests that are written inside the source they test.

#![warn(missing_docs)]

/// A list that uses again the places that were freed.
pub mod free_list;
/// The layouts: the order of the rows of a tree, and the walkers of each one.
pub mod layouts;
mod length_tree;
mod nested_stack_next;
mod parent_walker;
/// The printer that draws the branches of a tree.
pub mod pretty_debugger;
mod segmented_len;
mod spanned_tree;
mod unordered_children_walker;
#[cfg(feature = "visual_queries")]
pub mod visual_queries;
/// A second stack cut in frames, where a frame knows where its items start.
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
/// A node of a tree: the number of its row.
#[derive(Debug, Copy, Clone, PartialOrd, PartialEq, Eq, Ord, Hash, Default)]
pub struct TreeNodeRef(pub usize);
pub use layouts::post_order::cursor::PostOrderLayoutDfsCursor;
/// Whether a node has children.
#[derive(Debug)]
pub enum NodeKind {
    /// A node with children.
    Branch,
    /// A node with no children.
    Leaf,
}
impl TreeNodeRef {
    /// The node of the row `pos`.
    #[inline(always)]
    pub fn new(pos: usize) -> Self {
        TreeNodeRef(pos)
    }
    /// The row of the node.
    #[inline(always)]
    pub fn pos(&self) -> usize {
        self.0
    }
}
/// The walker behind [`LinearTree::filter_nodes_by_tag`]: the nodes whose tag passes a
/// function, in the order of the rows.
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
/// A tree stored as rows. This is the first thing a type says about itself.
///
/// A row is a node. The order of the rows is the order of the layout of the tree
/// ([`WalkableTree::Layout`]): in the post-order layout a branch comes after its children.
///
/// With it a type gets the post-order walk ([`WalkableTree::post_order_walker`] needs the
/// other two traits too) and the nodes of a tag ([`LinearTree::filter_nodes_by_tag`]).
pub trait LinearTree: Sized {
    /// What a node is: a small value that is copied, such as an enum or a number.
    type Tag: Copy + Debug + Eq + Hash + Ord;

    /// How many rows, so how many nodes, the tree has.
    fn len(&self) -> usize;
    /// Whether the tree has no node.
    fn is_empty(&self) -> bool;
    /// The tag of a node.
    fn get_tag(&self, n: TreeNodeRef) -> Self::Tag;
    /// How many children a node has. 0 for a leaf.
    fn get_child_count(&self, n: TreeNodeRef) -> usize;
    /// Whether the node has children.
    fn is_branch(&self, node: TreeNodeRef) -> bool {
        self.get_child_count(node) > 0
    }
    /// Whether the node has no children.
    fn is_leaf(&self, node: TreeNodeRef) -> bool {
        self.get_child_count(node) == 0
    }
    /// The nodes whose tag passes `f`, in the order of the rows.
    fn filter_nodes_by_tag<F: FnMut(Self::Tag) -> bool>(
        &self,
        f: F,
    ) -> impl Iterator<Item = TreeNodeRef> {
        FilterNodesByTag::new(f).iter(self)
    }
    /// Whether the node is a branch or a leaf.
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

/// A tree in the post-order layout that borrows its three columns. For a tree that is
/// only needed for a moment, with no type of its own.
pub struct TemporalTreePostOrder<'s, T> {
    /// The tag of each row.
    pub tags: &'s [T],
    /// How many children each row has.
    pub children: &'s [usize],
    /// How many descendants each row has.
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
/// A tree that knows how many nodes are under each node. This is the second thing a type
/// says.
///
/// `root`, `is_root` and `get_descendant_range` depend on the layout: a type gives them to
/// its layout, as `PostOrderLayout::root(self)`.
pub trait WithDescendant: LinearTree {
    /// How many nodes are under a node: its children, their children, and so on. 0 for a
    /// leaf.
    fn get_descendants_count(&self, n: TreeNodeRef) -> usize;
    /// The root of the tree. `None` when the tree is empty.
    fn root(&self) -> Option<TreeNodeRef>;
    /// Whether the node is the root.
    fn is_root(&self, n: TreeNodeRef) -> bool;
    /// The rows of the nodes under a node: one run of rows. `None` for a leaf.
    fn get_descendant_range(&self, n: TreeNodeRef) -> Option<Range<TreeNodeRef>>;
    /// [`WithDescendant::get_descendant_range`] as a range of numbers, for the post-order
    /// layout.
    fn get_descendant_range_usize(&self, n: TreeNodeRef) -> Option<Range<usize>> {
        PostOrderLayout::get_descendant_range(self, n).map(|x| x.start.0..x.end.0)
    }
    /// Whether `target` is under `from_ancestor`. A node is not under itself.
    #[inline(always)]
    fn is_descendant_of(&self, target: TreeNodeRef, from_ancestor: TreeNodeRef) -> bool {
        self.get_descendant_range(from_ancestor)
            .map(|x| x.contains(&target))
            .unwrap_or_default()
    }
}

/// A tree that answers `skip` by itself. It is [`WithDescendant`] written another way, for
/// [`TreeLayout::get_descendant_range_next`] and [`TreeLayout::skip_next`]. The walks and
/// the queries of the crate do not use it.
pub trait WithDescendantNext: LinearTree {
    /// How many nodes are under a node. 0 for a leaf.
    fn get_descendants_count(&self, n: TreeNodeRef) -> usize;
    /// The rows of the nodes under a node. `None` for a leaf.
    fn get_descendant_range(&self, n: TreeNodeRef) -> Option<Range<TreeNodeRef>>;
    /// The row that comes after a node and everything under it.
    fn skip(&self, n: TreeNodeRef) -> Option<TreeNodeRef>;
    /// Whether `target` is under `from_ancestor`.
    #[inline(always)]
    fn is_descendant_of(&self, target: TreeNodeRef, from_ancestor: TreeNodeRef) -> bool {
        self.get_descendant_range(from_ancestor)
            .map(|x| x.contains(&target))
            .unwrap_or_default()
    }
}

/// node tagged as skippable in all the walks
pub trait WithExtra: LinearTree {
    /// Whether the node is an extra: a node the reader of the tree does not care about, such
    /// as a space or a comment of a source.
    fn is_extra(&self, n: TreeNodeRef) -> bool;
    /// The one child of `n` that is not an extra. `None` when there is none, or more than
    /// one.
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

/// A concrete syntax tree: each node has a length in the source.
pub trait Cst: LinearTree {
    /// The length of the node in the source.
    fn get_source_len(&self, n: TreeNodeRef) -> usize;
}
/// A step of the post-order walk: a node, after everything under it.
#[derive(Debug)]
pub enum PostOrderEvent<Tag> {
    /// A node with no children.
    Leaf {
        /// The node.
        node: TreeNodeRef,
        /// Its tag.
        tag: Tag,
    },
    /// A node with children. Its children were given before it.
    Branch {
        /// The node.
        node: TreeNodeRef,
        /// Its tag.
        tag: Tag,
        /// How many children it has.
        child_count: usize,
    },
}
impl<Tag> PostOrderEvent<Tag> {
    /// The node of the step.
    pub fn node(&self) -> TreeNodeRef {
        match self {
            PostOrderEvent::Leaf { node, .. } => *node,
            PostOrderEvent::Branch { node, .. } => *node,
        }
    }
}
/// A step of the pre-order walk: a node, before everything under it.
#[derive(Copy, Clone, Debug)]
pub struct PreOrderEvent<Tag> {
    /// The node.
    pub node: TreeNodeRef,
    /// Its tag.
    pub tag: Tag,
    /// How deep the node is under the node the walk started at, which is at 0.
    pub deep: usize,
}

/// A step of the euler tour: a branch is given twice, when the walk goes in and when it
/// comes out.
#[derive(Copy, Clone, Debug)]
pub enum EulerTourEvent<Tag> {
    /// The walk goes into a branch. Its children follow.
    Start {
        /// The node.
        node: TreeNodeRef,
        /// Its tag.
        tag: Tag,
    },
    /// A node with no children.
    Leaf {
        /// The node.
        node: TreeNodeRef,
        /// Its tag.
        tag: Tag,
    },
    /// The walk comes out of a branch: all its children were given.
    End {
        /// The node.
        node: TreeNodeRef,
        /// Its tag.
        tag: Tag,
    },
}

impl<Tag> EulerTourEvent<Tag> {
    /// The node of the step.
    pub fn node(&self) -> TreeNodeRef {
        match self {
            EulerTourEvent::Start { node, .. } => *node,
            EulerTourEvent::Leaf { node, .. } => *node,
            EulerTourEvent::End { node, .. } => *node,
        }
    }
}

/// A tree with a layout. This is the third thing a type says, and it has nothing to write
/// but the layout: every method here is given.
///
/// The walks are iterators. The walker behind each one, a struct that does not borrow the
/// tree, is in [`layouts::post_order`] and at the root of the crate ([`AncestorsWalker`],
/// [`UnorderedChildrenWalker`]).
pub trait WalkableTree: WithDescendant {
    /// The order of the rows. [`PostOrderLayout`] is the one that is built.
    type Layout: Clone + Debug + Sized + TreeLayout;
    /// Compares two nodes by the order they were built in. In the post-order layout it is
    /// the order of the rows.
    fn construction_order_cmp(&self, left: TreeNodeRef, right: TreeNodeRef) -> Ordering {
        Self::Layout::construction_order_cmp(self, left, right)
    }
    /// Whether a node reached from `current_node`, with `skip` or as its child, could still
    /// have `potential_descendant` under it. It lets a search stop early.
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
    /// Every node after its children. In the post-order layout it is the rows in order.
    #[inline(always)]
    fn post_order_walker(&self) -> impl Iterator<Item = PostOrderEvent<Self::Tag>>
    where
        Self: Sized,
    {
        Self::Layout::post_order_walker(self)
    }
    /// Every node before its children, the children in the order of the source.
    #[inline(always)]
    fn pre_order_walker(&self) -> impl Iterator<Item = PreOrderEvent<Self::Tag>>
    where
        Self: Sized,
    {
        Self::Layout::pre_order_walker(self)
    }
    /// The pre-order walk of `node` and what is under it. `node` is at the depth 0.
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
    /// The euler tour of the tree: a branch when the walk goes in, its children, and the
    /// branch again when the walk comes out.
    #[inline(always)]
    fn euler_tour(&self) -> impl Iterator<Item = EulerTourEvent<Self::Tag>>
    where
        Self: Sized,
    {
        Self::Layout::euler_tour(self)
    }

    /// The euler tour without the nodes `filter` refuses. A refused node is left out with
    /// everything under it.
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

    /// The euler tour of `n` and what is under it.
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
    /// The child of `n` the layout reaches first. In the post-order layout it is its last
    /// child, the row before it. `None` for a leaf.
    #[inline(always)]
    fn get_unordered_first_child(&self, n: TreeNodeRef) -> Option<TreeNodeRef> {
        Self::Layout::get_unordered_first_child(self, n)
    }

    /// Goes over `n` and everything under it, to the next row of the layout. In the
    /// post-order layout it is the row before the first row under `n`: the sibling before
    /// `n`, when it has one. Use [`TreeLayout::next_sibling`] to stay under a parent.
    #[inline(always)]
    fn skip(&self, n: TreeNodeRef) -> Option<TreeNodeRef> {
        Self::Layout::skip(self, n)
    }

    /// `node_cound` nodes, starting at `source` and going on with [`WalkableTree::skip`].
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
    /// The nodes `n` is under, from the root down to its parent. `None` when `n` is not a
    /// row of the tree.
    #[inline(always)]
    fn ancestors_walker(&self, n: TreeNodeRef) -> Option<impl Iterator<Item = TreeNodeRef>>
    where
        Self: Sized,
    {
        AncestorsWalker::new(n, self).map(|walker| walker.iter(self))
    }

    /// The nodes `n` is under, from `ancestor` down to its parent. `None` when `n` is not
    /// under `ancestor`.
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

    /// The children of `n`, in the order the layout reaches them. In the post-order layout
    /// it is from the last child to the first.
    #[inline(always)]
    fn unordered_children_walker(&self, n: TreeNodeRef) -> impl Iterator<Item = TreeNodeRef> {
        UnorderedChildrenWalker::new(self, n).iter(self)
    }

    /// Whether `parent` is the parent of `target`.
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
    /// Whether the two nodes are siblings next to each other, in either order.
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
    /// Whether the two nodes have the same parent.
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
    /// The least common ancestor: the lowest node that has both under it, or is one of them.
    /// The lca of a node and itself is the node.
    fn lca(&self, left: TreeNodeRef, right: TreeNodeRef) -> TreeNodeRef {
        Self::Layout::lca(self, left, right)
    }
}

/// How a tree is printed: one line for each node, in pre-order. A type picks one as
/// [`DebuggableTree::Debugger`]. [`pretty_debugger::PrettyDebugger`] draws the branches.
pub trait TreeDebugger<T: LinearTree> {
    /// Makes the printer, before the first node.
    fn start(tree: &T) -> Self;
    /// Whether the node is printed. Every node is, unless a printer says otherwise.
    fn filter(&self, tree: &T, evt: &PreOrderEvent<T::Tag>) -> bool {
        true
    }
    /// Writes what comes before the text of a node: here, a space for each level and `space`
    /// more.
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
    /// Writes the name of a field of a node, on the line of the node: `name: `.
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
    /// Writes a node.
    fn debug_node(
        &mut self,
        f: &mut Formatter<'_>,
        evt: PreOrderEvent<T::Tag>,
        tree: &T,
    ) -> fmt::Result;
}

/// A tree and its printer: its `Debug` prints the tree. Made by
/// [`DebuggableTree::get_debugger`].
pub struct DebugTree<'s, T, TD> {
    tree: &'s T,
    node: Option<TreeNodeRef>,
    _td: PhantomData<TD>,
}
impl<'s, T, TD> DebugTree<'s, T, TD> {
    /// The printer of the whole tree.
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

/// A tree that can be printed: `println!("{:?}", tree.get_debugger())`.
pub trait DebuggableTree: WalkableTree {
    /// The printer of the tree.
    type Debugger: TreeDebugger<Self>;
    /// Prints the whole tree.
    fn get_debugger(&self) -> DebugTree<Self, Self::Debugger> {
        DebugTree {
            tree: self,
            node: None,
            _td: Default::default(),
        }
    }
    /// Prints `node` and what is under it.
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
