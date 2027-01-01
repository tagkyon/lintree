//! The queries by line and column of a source. Behind the feature `visual_queries`.
//!
//! A [`VisualQueryable`] is a tree with spans and the source it was read from. From an
//! offset in the source it answers the leaf that is right above it or right below it, at
//! the same column.
//!
//! It is made for tests that are written inside the source they test: a mark on a line of
//! its own, under a node or over it, says which node the test is about, and the runner
//! finds the node with [`VisualQueryable::up_query`] or [`VisualQueryable::down_query`].
//! The leaves whose tag is a container ([`IsVisualQueryExtra`]), such as a space or a
//! comment, are looked through, so the marks can be in comments. The same two queries are
//! what the up and down keys of an editor need.

use crate::spanned_tree::WithSpans;
use crate::{GenericSpannedTree, LinearTree, PostOrderEvent, TreeNodeRef, WalkableTree};
use line_index::{LineCol, LineIndex, TextSize};
use std::cmp::Ordering;
use std::str::FromStr;


#[derive(Clone)]
pub struct InverseSpanItem {
    start: usize,
    end: Option<usize>,
    node: Option<TreeNodeRef>,
}

impl InverseSpanItem {
    pub fn search_offset(offset: usize) -> Self {
        InverseSpanItem {
            start: offset,
            end: None,
            node: None,
        }
    }
}

impl PartialEq<Self> for InverseSpanItem {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for InverseSpanItem {}

impl PartialOrd<Self> for InverseSpanItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for InverseSpanItem {
    fn cmp(&self, other: &Self) -> Ordering {
        if let Some(self_end) = self.end {
            if let Some(_) = other.end {
                self.start.cmp(&other.start)
            } else {
                match self.start.cmp(&other.start) {
                    Ordering::Equal => Ordering::Equal,
                    Ordering::Less => match self_end.cmp(&other.start) {
                        Ordering::Less | Ordering::Equal => Ordering::Less,
                        Ordering::Greater => Ordering::Equal,
                    },
                    Ordering::Greater => Ordering::Greater,
                }
            }
        } else {
            if let Some(other_end) = other.end {
                match self.start.cmp(&other.start) {
                    Ordering::Equal => Ordering::Equal,
                    Ordering::Less => Ordering::Less,

                    Ordering::Greater => match other_end.cmp(&self.start) {
                        Ordering::Greater | Ordering::Equal => Ordering::Less,
                        Ordering::Less => Ordering::Equal,
                    },
                }
            } else {
                self.start.cmp(&other.start)
            }
        }
    }
}
#[derive(Clone)]
pub struct InverseSpanIndex {
    index: Vec<InverseSpanItem>,
}
impl InverseSpanIndex {
    pub fn new<T>(ast: &T) -> Self
    where
        T: WalkableTree + WithSpans,
    {
        let mut index: Vec<InverseSpanItem> = Default::default();

        for event in ast.post_order_walker() {
            match event {
                PostOrderEvent::Leaf { node, .. } => {
                    let span = ast.get_span(node);
                    if span[1] - span[0] > 0 {
                        index.push(InverseSpanItem {
                            start: span[0],
                            end: Some(span[1]),
                            node: Some(node),
                        });
                    }
                }
                PostOrderEvent::Branch { .. } => continue,
            }
        }
        InverseSpanIndex { index }
    }
    pub fn get_node_at_offset(&self, offset: usize) -> Option<TreeNodeRef> {
        match self
            .index
            .binary_search(&InverseSpanItem::search_offset(offset))
        {
            Ok(index) => self.index[index].node,
            Err(_) => None,
        }
    }
}

#[derive(Clone)]
pub struct VisualQueryable<T> {
    pub tree: T,
    inverse_span_index: InverseSpanIndex,
    line_index: LineIndex,
}

pub trait IsVisualQueryExtra {
    fn is_visual_query_container(&self) -> bool;
}

impl<T: LinearTree> VisualQueryable<T>
where
    T::Tag: IsVisualQueryExtra,
{
    //return first terminal that match a down query
    pub fn down_query(&self, offset: usize) -> Option<TreeNodeRef> {
        let LineCol { line, col: column } = self
            .line_index
            .line_col(TextSize::new(offset.try_into().unwrap()));


        let mut current_line = line + 1;
        while let Some(offset) = self.line_index.offset(LineCol {
            line: current_line,
            col: column,
        }) {
            if let Some(node) = self.inverse_span_index.get_node_at_offset(offset.into()) {
                let tag = self.tree.get_tag(node);
                if tag.is_visual_query_container() {
                    current_line += 1;
                } else {
                    return Some(node);
                }
            } else {
                current_line += 1;
            }
        }
        None
    }
    pub fn up_query(&self, offset: usize) -> Option<TreeNodeRef> {
        let LineCol { line, col: column } = self
            .line_index
            .line_col(TextSize::new(offset.try_into().unwrap()));
        if line == 0 {
            return None;
        }
        let mut current_line = line - 1;
        while let Some(offset) = self.line_index.offset(LineCol {
            line: current_line,
            col: column,
        }) {
            if let Some(node) = self.inverse_span_index.get_node_at_offset(offset.into()) {
                let tag = self.tree.get_tag(node);

                if tag.is_visual_query_container() {
                    if current_line == 0 {
                        return None;
                    }
                    current_line -= 1;
                } else {
                    return Some(node);
                }
            } else {
                if current_line == 0 {
                    return None;
                }
                current_line -= 1;
            }
        }
        None
    }
}
impl<T: FromStr + WalkableTree + WithSpans> FromStr for VisualQueryable<T> {
    type Err = T::Err;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let ast: T = s.parse()?;
        let inverse_span_index = InverseSpanIndex::new(&ast);
        Ok(VisualQueryable {
            tree: ast,
            inverse_span_index,
            line_index: LineIndex::new(s),
        })
    }
}
