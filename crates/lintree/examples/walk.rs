//! A type of your own as a linear tree: what it has to say, and what it gets.
//!
//! ```bash
//! cargo run -p lintree --example walk
//! ```

use lintree::layouts::TreeLayout;
use lintree::pretty_debugger::PrettyDebugger;
use lintree::{DebuggableTree, LinearTree, PostOrderLayout, TreeNodeRef, WalkableTree, WithDescendant};
use std::ops::Range;
use walker_traits::Walker;

/// The tree `a(b(d, e), c)` in post-order: a branch comes after its children.
struct Tree {
    tags: Vec<char>,
    children: Vec<usize>,
    descendants: Vec<usize>,
}

impl LinearTree for Tree {
    type Tag = char;

    fn len(&self) -> usize {
        self.tags.len()
    }

    fn is_empty(&self) -> bool {
        self.tags.is_empty()
    }

    fn get_tag(&self, n: TreeNodeRef) -> char {
        self.tags[n.0]
    }

    fn get_child_count(&self, n: TreeNodeRef) -> usize {
        self.children[n.0]
    }
}

impl WithDescendant for Tree {
    fn get_descendants_count(&self, n: TreeNodeRef) -> usize {
        self.descendants[n.0]
    }

    fn root(&self) -> Option<TreeNodeRef> {
        PostOrderLayout::root(self)
    }

    fn is_root(&self, n: TreeNodeRef) -> bool {
        PostOrderLayout::is_root(self, n)
    }

    fn get_descendant_range(&self, n: TreeNodeRef) -> Option<Range<TreeNodeRef>> {
        PostOrderLayout::get_descendant_range(self, n)
    }
}

impl WalkableTree for Tree {
    type Layout = PostOrderLayout;
}

impl DebuggableTree for Tree {
    type Debugger = PrettyDebugger<Self>;
}

fn main() {
    let tree = Tree {
        //         0    1    2    3    4
        tags: vec!['d', 'e', 'b', 'c', 'a'],
        children: vec![0, 0, 2, 0, 2],
        descendants: vec![0, 0, 2, 0, 4],
    };
    let (d, e, b, c) = (TreeNodeRef(0), TreeNodeRef(1), TreeNodeRef(2), TreeNodeRef(3));

    println!("{:?}", tree.get_debugger());
    println!();
    println!("lca(d, e) = {:?}", tree.get_tag(tree.lca(d, e)));
    println!("lca(e, c) = {:?}", tree.get_tag(tree.lca(e, c)));
    println!("d is under b: {}", tree.is_descendant_of(d, b));

    let pre_order: String = tree.pre_order_walker().make_iter(&tree).map(|event| event.tag).collect();
    println!("pre-order: {pre_order}");

    let above_e: String = tree.ancestors_walker(e).make_iter(&tree).map(|n| tree.get_tag(n)).collect();
    println!("above e: {above_e}");
}
