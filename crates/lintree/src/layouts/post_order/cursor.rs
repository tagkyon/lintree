use crate::layouts::TreeLayout;
use crate::nested_stack_next::SegmentedStack;
use crate::{LinearTree, PostOrderLayout, TreeNodeRef, WithDescendant, WithExtra};
use std::marker::PhantomData;

/// A cursor over a tree in the post-order layout: it is at a node, and goes down to its
/// first child, right to its next sibling, and up to its parent.
///
/// The cursor does not hold the tree: the tree is given at each move. It never goes above
/// the node it was started at.
#[derive(Debug)]
pub struct PostOrderLayoutDfsCursor<T> {
    ns: SegmentedStack<TreeNodeRef, TreeNodeRef>,
    _tree: PhantomData<T>,
}

/// What a search says at a node, for a search of the cursor that is not built yet.
pub enum DfsSearchControl {
    //go to the next sibling
    /// Go to the next sibling.
    Right,
    // go to the first child
    /// Go to the first child.
    Down,
    // break the walk
    /// Stop the walk.
    Break,
    //end the walk
    /// The node is found: end the walk.
    EndHere,
    //go to the next item in the queue
    /// Go to the next node of the walk.
    Next,
}

/// What a search of the cursor answers, for a search that is not built yet.
pub enum DfsSearchResult {
    /// Nothing was found.
    None,
    /// The search was stopped at this node.
    BreakOn(TreeNodeRef),
    /// The node that was found.
    FoundOn(TreeNodeRef),
}
impl<T> Default for PostOrderLayoutDfsCursor<T> {
    fn default() -> Self {
        PostOrderLayoutDfsCursor {
            ns: Default::default(),
            _tree: Default::default(),
        }
    }
}
impl<T> PostOrderLayoutDfsCursor<T> {
    /// A cursor with room for `base_stack` nodes and `frame_stack` levels.
    pub fn with_capacity(base_stack: usize, frame_stack: usize) -> Self {
        PostOrderLayoutDfsCursor {
            ns: SegmentedStack::with_capacity(base_stack, frame_stack),
            _tree: Default::default(),
        }
    }
    /// The node the cursor is at. `None` before [`PostOrderLayoutDfsCursor::start`].
    pub fn current_node(&self) -> Option<TreeNodeRef> {
        self.ns.current_frame_data().copied()
    }
}
impl<T: WithDescendant> PostOrderLayoutDfsCursor<T> {
    /// Puts the cursor at `n`. What it held before is dropped.
    pub fn start(&mut self, n: TreeNodeRef) {
        self.ns.truncate_nested();
        self.ns.push_frame(n);
    }
    /// Goes to the next sibling, in the order of the source. `None`, and the cursor stays,
    /// when there is none or when the cursor is at the node it was started at.
    pub fn right(&mut self, tree: &T) -> Option<TreeNodeRef> {
        //remove current node
        if self.ns.frame_len() <= 1 {
            None
        } else {
            let last = self.ns.discard_frame().unwrap();
            if let Some(next_child) = self.ns.pop() {
                self.ns.push_frame(next_child);
                Some(next_child)
            } else {
                self.ns.push_frame(last);
                None
            }
        }
    }
    /// Brings the cursor back to `node`, after it went under it.
    pub fn end_tour(&mut self, node: TreeNodeRef, tree: &T) {
        while let Some(frame) = self.ns.discard_frame() {
            if frame == node {
                self.ns.push_frame(frame);
                return;
            } else if tree.is_descendant_of(node, frame) {
                self.ns.push_frame(frame);
                return;
            } else if !tree.is_descendant_of(frame, node) {
                unreachable!("[EndTour]: invalid branch")
            }
        }
        unreachable!("[EndTour]: source did not exist in the frame")
    }
    /// find the first child in which the predicate returns true
    /// this does not affect the cursor stack that is why is called a tour
    pub fn tour_find_child<P: FnMut(TreeNodeRef) -> bool>(
        &mut self,
        tree: &T,
        predicate: P,
    ) -> Option<TreeNodeRef> {
        let source_node = self.current_node().unwrap();
        if let Some(_) = self.down(tree) {
            if let Some(x) = self.right_until(tree, None, predicate) {
                //end tour
                self.end_tour(source_node, tree);
                Some(x)
            } else {
                //end tour
                self.end_tour(source_node, tree);
                None
            }
        } else {
            None
        }
    }

    /// The first node that passes `predicate`, from the node the cursor is at and going
    /// right. The cursor stops there. When `prev` is the node the cursor is at, that node is
    /// not asked again.
    pub fn right_until<P: FnMut(TreeNodeRef) -> bool>(
        &mut self,
        tree: &T,
        prev: Option<TreeNodeRef>,
        mut predicate: P,
    ) -> Option<TreeNodeRef> {
        let current_node = self.current_node().unwrap();
        if let Some(p) = prev {
            if p != current_node && predicate(current_node) {
                return Some(current_node);
            }
        } else if predicate(current_node) {
            return Some(current_node);
        }

        while let Some(l) = self.right(tree) {
            if predicate(l) {
                return Some(l);
            }
        }
        None
    }

    /*
    /// search a single node
    /// use this search if you are looking for a single node that match a predicate
    /// and the cursor can go back after a deposition is made
    pub fn dfs_single_node_search<V, F: FnMut(&T, TreeNodeRef) -> DfsSearchControl>(
        &mut self,
        tree: &T,
        mut s_fn: F,
    ) -> DfsSearchResult {
        //todo checck if a walk have start or not
        //todo unstarted call should call down to go to the first child
        //todo: started call should call dfs_next to to to the ne
        if let Some(next) = self.down(tree) {
            let mut child = next;
            loop {
                match s_fn(tree, child) {
                    DfsSearchControl::Right => {
                        if let Some(n) = self.right(tree) {
                            child = n;
                        } else if let Some(n) = self.next_dfs(tree) {
                            child = n;
                        } else {
                            return DfsSearchResult::None;
                        }
                    }
                    DfsSearchControl::Down => {
                        if let Some(n) = self.down(tree) {
                            child = n;
                        } else if let Some(n) = self.next_dfs(tree) {
                            child = n;
                        } else {
                            return DfsSearchResult::None;
                        }
                    }
                    DfsSearchControl::Break => return DfsSearchResult::BreakOn(child),
                    DfsSearchControl::EndHere => return DfsSearchResult::FoundOn(child),
                    DfsSearchControl::Next => {
                        //next_dfs
                        if let Some(n) = self.next_dfs(tree) {
                            child = n;
                        } else {
                            return DfsSearchResult::None;
                        }
                    }
                }
            }
        } else {
            DfsSearchResult::None
        }
    }
    pub fn next_dfs(&mut self, tree: &T) -> Option<TreeNodeRef> {
        todo!()
    }*/
    /// Goes to the parent. `None`, and the cursor stays, at the node it was started at.
    pub fn up(&mut self, tree: &T) -> Option<TreeNodeRef> {
        //don't pop the root (start node)
        if self.ns.frame_len() <= 1 {
            None
        } else {
            self.ns.discard_frame();
            self.ns.truncate(0);
            self.ns.current_frame_data().copied()
        }
    }

    /// Goes up as far as it can. The last node it reached, `None` when it did not move.
    pub fn up_most(&mut self, tree: &T) -> Option<TreeNodeRef> {
        let mut last = None;
        while let Some(l) = self.up(tree) {
            last = Some(l)
        }
        last
    }
    /// Goes right as far as it can. The last node it reached, `None` when it did not move.
    pub fn right_most(&mut self, tree: &T) -> Option<TreeNodeRef> {
        let mut last = None;
        while let Some(l) = self.right(tree) {
            last = Some(l)
        }
        last
    }
    /// Goes down as far as it can, by first children. The last node it reached, `None` when
    /// it did not move.
    pub fn down_most(&mut self, tree: &T) -> Option<TreeNodeRef> {
        let mut last = None;
        while let Some(l) = self.down(tree) {
            last = Some(l)
        }
        last
    }
    /// Goes to the first child, in the order of the source. `None`, and the cursor stays, at
    /// a leaf.
    pub fn down(&mut self, tree: &T) -> Option<TreeNodeRef> {
        if let Some(branch) = self.ns.current_frame_data().copied() {
            if tree.is_branch(branch) {
                let mut prev_child: Option<TreeNodeRef> = None;
                while let Some(next) =
                    PostOrderLayout::next_unordered_child(tree, branch, prev_child)
                {
                    prev_child = Some(next);
                    self.ns.push(next);
                }
                let first_child = self.ns.pop().unwrap();
                debug_assert!(first_child == prev_child.unwrap());
                self.ns.push_frame(first_child);
                return Some(first_child);
            }
        }
        None
    }

    /// Calls `visitor` at each child that is not an extra, with the cursor at the child.
    /// Answers how many there were. The cursor ends where it was.
    pub fn tour_children_ignore_extra<P: FnMut(&mut Self, &T) -> bool>(
        &mut self,
        tree: &T,
        mut visitor: P,
    ) -> usize
    where
        T: WithExtra,
    {
        let current_node = self.current_node().unwrap();
        let mut hits = 0;
        if self.down(tree).is_some() {
            loop {
                let child = self.current_node().unwrap();
                if !tree.is_extra(child) {
                    (visitor)(self, tree);
                    hits += 1;
                }
                //next
                if self.right(tree).is_none() {
                    break;
                }
            }
        }
        self.end_tour(current_node, tree);
        hits
    }
}
