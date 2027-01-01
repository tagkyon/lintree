use crate::{PostOrderEvent, PreOrderEvent, TreeDebugger, TreeNodeRef, WalkableTree, WithExtra};
use std::fmt::{Formatter, Write};
use std::marker::PhantomData;

/// Trait for customizing which nodes are considered "significant" for tree visualization
pub trait NodeFilter<T> {
    /// Returns true if the node should be included in tree structure calculations
    fn include_node(tree: &T, node: TreeNodeRef) -> bool;
}

/// Includes all nodes in tree structure
pub struct IncludeAll;

impl<T: WalkableTree> NodeFilter<T> for IncludeAll {
    fn include_node(_tree: &T, _node: TreeNodeRef) -> bool {
        true
    }
}

/// Excludes "extra" nodes from tree structure (for WithExtra trees)
pub struct ExcludeExtras;

impl<T: WalkableTree + WithExtra> NodeFilter<T> for ExcludeExtras {
    fn include_node(tree: &T, node: TreeNodeRef) -> bool {
        !tree.is_extra(node)
    }
}

/// Generic pretty debugger that works with any node filter
pub struct PrettyDebuggerBase<T, F: NodeFilter<T>> {
    is_last_child: Vec<bool>,
    vertical_line: char,
    ancestors: Vec<TreeNodeRef>,
    _tree: PhantomData<T>,
    _filter: PhantomData<F>,
}

impl<T, F> PrettyDebuggerBase<T, F>
where
    T: WalkableTree,
    F: NodeFilter<T>,
{
    fn new(tree: &T) -> Self {
        let mut stack: Vec<TreeNodeRef> = Vec::new();
        let mut is_last_child: Vec<bool> = Vec::new();

        for event in tree.post_order_walker() {
            match event {
                PostOrderEvent::Leaf { node, .. } => {
                    is_last_child.push(false);
                    stack.push(node);
                }
                PostOrderEvent::Branch {
                    node, child_count, ..
                } => {
                    let mut last_found = false;
                    for _ in 0..child_count {
                        let item = stack.pop().unwrap();
                        if !last_found && F::include_node(tree, item) {
                            is_last_child[item.0] = true;
                            last_found = true;
                        }
                    }
                    is_last_child.push(false);
                    stack.push(node);
                }
            }
        }

        if let Some(root) = tree.root() {
            is_last_child[root.0] = true;
        }

        Self {
            is_last_child,
            vertical_line: '┃',
            ancestors: vec![],
            _tree: PhantomData,
            _filter: PhantomData,
        }
    }

    fn base_pad(
        &mut self,
        f: &mut Formatter<'_>,
        evt: &PreOrderEvent<T::Tag>,
        _tree: &T,
        space: usize,
    ) -> std::fmt::Result {
        f.write_char('\n')?;
        let debug_ancestors = &self.ancestors[(self.ancestors.len().saturating_sub(evt.deep))..];

        if evt.deep == 0 {
            f.write_char(self.vertical_line)?;
            f.write_char(' ')?;
        } else {
            for index in 1..evt.deep {
                if self.is_last_child[debug_ancestors[index].0] {
                    f.write_char(' ')?;
                } else {
                    f.write_char('┆')?;
                }
                f.write_char(' ')?;
            }

            if self.is_last_child[evt.node.0] {
                f.write_char(' ')?;
            } else {
                f.write_char('┆')?;
            }
            f.write_char(' ')?;
            f.write_char(self.vertical_line)?;
        }

        for _ in 0..space {
            f.write_char(' ')?;
        }
        Ok(())
    }

    fn debug_node_impl(
        &mut self,
        f: &mut Formatter<'_>,
        evt: PreOrderEvent<T::Tag>,
        tree: &T,
    ) -> core::fmt::Result {
        self.ancestors.clear();
        for a in tree.ancestors_walker(evt.node).into_iter().flatten() {
            self.ancestors.push(a);
        }
        if evt.deep > 0 {
            let debug_ancestors = &self.ancestors[(self.ancestors.len().saturating_sub(evt.deep))..];
            for index in 1..evt.deep {
                if self.is_last_child[debug_ancestors[index].0] {
                    f.write_char(' ')?;
                } else {
                    f.write_char('┆')?;
                }
                f.write_char(' ')?;
            }
            if self.is_last_child[evt.node.0] {
                f.write_char('┗')?;
                f.write_char('━')?;
            } else {
                f.write_char(self.vertical_line)?;
                f.write_char('━')?;
            }
        }



        let tag = format!("{:?}", evt.tag)
            .replace("\r\n", " ")
            .replace('\n', " ");
        core::fmt::Display::fmt(&tag, f)?;
        f.write_char(' ')?;
        f.write_char('[')?;
        // Note: debug_field is called on the trait implementation, not here
        core::fmt::Debug::fmt(&evt.node.0, f)?;
        f.write_char(']')?;

        Ok(())
    }
}

/// The printer that draws the branches of a tree, every node in it.
pub type PrettyDebugger<T> = PrettyDebuggerBase<T, IncludeAll>;
/// The printer that draws the branches of a tree, without the extras
/// ([`crate::WithExtra`]).
pub type PrettyDebuggerIgnoreExtras<T> = PrettyDebuggerBase<T, ExcludeExtras>;

// Implement TreeDebugger for the generic version
impl<T> TreeDebugger<T> for PrettyDebuggerBase<T, IncludeAll>
where
    T: WalkableTree,
{
    fn start(tree: &T) -> Self {
        Self::new(tree)
    }
    fn pad(
        &mut self,
        f: &mut Formatter<'_>,
        evt: &PreOrderEvent<T::Tag>,
        tree: &T,
        space: usize,
    ) -> std::fmt::Result {
        self.base_pad(f, evt, tree, space)
    }

    fn debug_node(
        &mut self,
        f: &mut Formatter<'_>,
        evt: PreOrderEvent<T::Tag>,
        tree: &T,
    ) -> core::fmt::Result {
        self.debug_node_impl(f, evt, tree)
    }
}

// Specialization for ExcludeExtras to add filtering
impl<T> TreeDebugger<T> for PrettyDebuggerBase<T, ExcludeExtras>
where
    T: WalkableTree + WithExtra,
{
    fn start(tree: &T) -> Self {
        Self::new(tree)
    }

    fn filter(&self, tree: &T, evt: &PreOrderEvent<T::Tag>) -> bool {
        !tree.is_extra(evt.node)
    }
    fn pad(
        &mut self,
        f: &mut Formatter<'_>,
        evt: &PreOrderEvent<T::Tag>,
        tree: &T,
        space: usize,
    ) -> std::fmt::Result {
        self.base_pad(f, evt, tree, space)
    }
    fn debug_node(
        &mut self,
        f: &mut Formatter<'_>,
        evt: PreOrderEvent<T::Tag>,
        tree: &T,
    ) -> core::fmt::Result {
        self.debug_node_impl(f, evt, tree)
    }
}
