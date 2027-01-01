//! The vectors of the post-order layout: for a set of trees, what every walker and every
//! query of the crate answers, written as JSON in `vectors/post_order.json`.
//!
//! The Rust crate is the reference. The TypeScript package reads the same file and has to
//! answer the same (`packages/lintree/test/vectors.test.ts`).
//!
//! The file is checked in. After a change that moves an answer, write it again:
//!
//! ```bash
//! LINTREE_WRITE_VECTORS=1 cargo test -p lintree --test vectors
//! ```

use lintree::layouts::TreeLayout;
use lintree::pretty_debugger::{PrettyDebugger, PrettyDebuggerIgnoreExtras};
use lintree::{
    DebugTree, DebuggableTree, EulerTourEvent, LengthTree, LinearTree, NodeKind, PostOrderEvent,
    PostOrderLayout, PostOrderLayoutDfsCursor, PreOrderEvent, SpannedTree, TreeNodeRef,
    WalkableTree, WithDescendant, WithExtra, WithSpans,
};
use serde_json::{json, Value};
use std::fmt;
use std::ops::Range;
use std::path::PathBuf;

/// A tag that is printed as its text, with no quotes.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Name(&'static str);

impl fmt::Debug for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// A tree in post-order: a branch comes after its children, and the root is the last row.
/// A node whose tag starts with `_` is an extra.
#[derive(Clone)]
struct Tree {
    tags: Vec<Name>,
    children: Vec<usize>,
    descendants: Vec<usize>,
}

impl LinearTree for Tree {
    type Tag = Name;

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

impl WithExtra for Tree {
    fn is_extra(&self, n: TreeNodeRef) -> bool {
        self.tags[n.0].0.starts_with('_')
    }
}

impl WalkableTree for Tree {
    type Layout = PostOrderLayout;
}

impl DebuggableTree for Tree {
    type Debugger = PrettyDebugger<Self>;
}

/// A tree as it is written in a case: a tag, and what is under it.
struct Nested(&'static str, Vec<Nested>);

fn leaf(tag: &'static str) -> Nested {
    Nested(tag, vec![])
}

fn branch(tag: &'static str, under: Vec<Nested>) -> Nested {
    Nested(tag, under)
}

impl Tree {
    fn empty() -> Tree {
        Tree { tags: vec![], children: vec![], descendants: vec![] }
    }

    fn of(nested: &Nested) -> Tree {
        let mut tree = Tree::empty();
        tree.put(nested);
        tree
    }

    /// Puts a node after all under it, and gives how many rows it took.
    fn put(&mut self, nested: &Nested) -> usize {
        let mut rows = 0;
        for under in &nested.1 {
            rows += self.put(under);
        }
        self.tags.push(Name(nested.0));
        self.children.push(nested.1.len());
        self.descendants.push(rows);
        rows + 1
    }
}

/// A generator of numbers that gives the same ones on every machine.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

const TAGS: [&str; 8] = ["a", "b", "c", "d", "e", "f", "_x", "_y"];

/// A tree of at most `budget` nodes.
fn random_tree(numbers: &mut Random, budget: &mut usize, deep: usize) -> Nested {
    *budget -= 1;
    let tag = TAGS[numbers.below(TAGS.len() as u64) as usize];
    let mut under = vec![];
    if deep < 5 {
        let wanted = numbers.below(5) as usize;
        for _ in 0..wanted {
            if *budget == 0 {
                break;
            }
            under.push(random_tree(numbers, budget, deep + 1));
        }
    }
    Nested(tag, under)
}

fn cases() -> Vec<(String, Tree)> {
    let mut cases = vec![
        ("empty".to_string(), Tree::empty()),
        ("one leaf".to_string(), Tree::of(&leaf("a"))),
        ("one child".to_string(), Tree::of(&branch("a", vec![leaf("b")]))),
        (
            "three leaves".to_string(),
            Tree::of(&branch("a", vec![leaf("b"), leaf("c"), leaf("d")])),
        ),
        (
            "a chain".to_string(),
            Tree::of(&branch("a", vec![branch("b", vec![branch("c", vec![leaf("d")])])])),
        ),
        (
            "two levels".to_string(),
            Tree::of(&branch(
                "a",
                vec![
                    branch("b", vec![leaf("d"), leaf("e")]),
                    leaf("c"),
                    branch("f", vec![leaf("g"), branch("h", vec![leaf("i"), leaf("j")])]),
                ],
            )),
        ),
        (
            "extras".to_string(),
            Tree::of(&branch(
                "a",
                vec![
                    leaf("_space"),
                    branch("b", vec![leaf("_space"), leaf("c"), leaf("_comment")]),
                    leaf("_space"),
                    branch("_skipped", vec![leaf("d"), leaf("e")]),
                    branch("f", vec![leaf("_space")]),
                    leaf("g"),
                    leaf("_space"),
                ],
            )),
        ),
        (
            "a tag of two lines".to_string(),
            Tree::of(&branch("a\nb", vec![leaf("c\r\nd"), leaf("e")])),
        ),
    ];
    let mut numbers = Random(0x9E37_79B9_7F4A_7C15);
    for n in 0..12 {
        let mut budget = 4 + (n * 2);
        let nested = random_tree(&mut numbers, &mut budget, 0);
        cases.push((format!("random {n}"), Tree::of(&nested)));
    }
    cases
}

fn node(n: Option<TreeNodeRef>) -> Value {
    match n {
        Some(n) => json!(n.0),
        None => Value::Null,
    }
}

fn nodes(walk: impl Iterator<Item = TreeNodeRef>) -> Value {
    Value::Array(walk.map(|n| json!(n.0)).collect())
}

fn post_order(event: PostOrderEvent<Name>) -> Value {
    match event {
        PostOrderEvent::Leaf { node, tag } => json!({"kind": "leaf", "node": node.0, "tag": tag.0}),
        PostOrderEvent::Branch { node, tag, child_count } => {
            json!({"kind": "branch", "node": node.0, "tag": tag.0, "childCount": child_count})
        }
    }
}

fn pre_order(event: PreOrderEvent<Name>) -> Value {
    json!({"node": event.node.0, "tag": event.tag.0, "deep": event.deep})
}

fn euler(event: EulerTourEvent<Name>) -> Value {
    match event {
        EulerTourEvent::Start { node, tag } => json!({"kind": "start", "node": node.0, "tag": tag.0}),
        EulerTourEvent::Leaf { node, tag } => json!({"kind": "leaf", "node": node.0, "tag": tag.0}),
        EulerTourEvent::End { node, tag } => json!({"kind": "end", "node": node.0, "tag": tag.0}),
    }
}

/// Every node of the tree, walked with the cursor: down where it can, then right, then up.
fn cursor_walk(tree: &Tree, from: TreeNodeRef) -> Value {
    let mut cursor: PostOrderLayoutDfsCursor<Tree> = PostOrderLayoutDfsCursor::default();
    cursor.start(from);
    let mut steps = vec![json!(["start", from.0])];
    'walk: loop {
        if let Some(n) = cursor.down(tree) {
            steps.push(json!(["down", n.0]));
            continue;
        }
        loop {
            if let Some(n) = cursor.right(tree) {
                steps.push(json!(["right", n.0]));
                continue 'walk;
            }
            match cursor.up(tree) {
                Some(n) => steps.push(json!(["up", n.0])),
                None => break 'walk,
            }
        }
    }
    Value::Array(steps)
}

/// The tours of the cursor from a node, and how far it goes in each direction.
fn cursor_tours(tree: &Tree, from: TreeNodeRef) -> Value {
    let mut cursor: PostOrderLayoutDfsCursor<Tree> = PostOrderLayoutDfsCursor::default();
    cursor.start(from);
    let found = cursor.tour_find_child(tree, |child| !tree.is_extra(child));
    let after_find = cursor.current_node();
    let mut visited = vec![];
    let hits = cursor.tour_children_ignore_extra(tree, |cursor, _| {
        visited.push(cursor.current_node().unwrap().0);
        true
    });
    let after_children = cursor.current_node();
    let down_most = cursor.down_most(tree);
    let right_most = cursor.right_most(tree);
    let right_until = {
        let mut other: PostOrderLayoutDfsCursor<Tree> = PostOrderLayoutDfsCursor::default();
        other.start(from);
        match other.down(tree) {
            Some(first) => node(other.right_until(tree, Some(first), |n| tree.is_leaf(n))),
            None => Value::Null,
        }
    };
    let up_most = cursor.up_most(tree);
    json!({
        "found": node(found),
        "afterFind": node(after_find),
        "visited": visited,
        "hits": hits,
        "afterChildren": node(after_children),
        "downMost": node(down_most),
        "rightMost": node(right_most),
        "rightUntilALeaf": right_until,
        "upMost": node(up_most),
    })
}

fn case(name: &str, tree: &Tree) -> Value {
    let all: Vec<TreeNodeRef> = (0..tree.len()).map(TreeNodeRef).collect();
    let each = |f: &dyn Fn(TreeNodeRef) -> Value| Value::Array(all.iter().map(|n| f(*n)).collect());
    let pairs = |f: &dyn Fn(TreeNodeRef, TreeNodeRef) -> Value| {
        Value::Array(
            all.iter()
                .map(|a| Value::Array(all.iter().map(|b| f(*a, *b)).collect()))
                .collect(),
        )
    };

    // the length of a leaf is of its own; a branch is as long as what is under it
    let mut lens: Vec<usize> = vec![];
    for n in &all {
        let len = if tree.is_leaf(*n) {
            (n.0 % 3) + 1
        } else {
            tree.unordered_children_walker(*n).map(|c| lens[c.0]).sum()
        };
        lens.push(len);
    }
    let with_lens = LengthTree { inner: tree, lens: &lens };
    let spans = with_lens.get_spans();
    let spanned = SpannedTree { inner: tree.clone(), spans: spans.clone() };
    let with_lens_owned = LengthTree { inner: tree.clone(), lens: &lens };

    json!({
        "name": name,
        "tags": tree.tags.iter().map(|t| t.0).collect::<Vec<_>>(),
        "children": tree.children,
        "descendants": tree.descendants,
        "lens": lens,

        "root": node(tree.root()),
        "isRoot": each(&|n| json!(tree.is_root(n))),
        "nodeKind": each(&|n| match tree.node_kind(n) {
            NodeKind::Branch => json!("branch"),
            NodeKind::Leaf => json!("leaf"),
        }),
        "descendantRange": each(&|n| match tree.get_descendant_range(n) {
            Some(range) => json!([range.start.0, range.end.0]),
            None => Value::Null,
        }),
        "firstChild": each(&|n| node(tree.get_unordered_first_child(n))),
        "skip": each(&|n| node(tree.skip(n))),
        "skipReverse": each(&|n| {
            let mut count = 1;
            let mut at = n;
            while let Some(next) = tree.skip(at) {
                count += 1;
                at = next;
            }
            nodes(tree.skip_reverse_walker(n, count))
        }),
        "childrenOf": each(&|n| nodes(tree.unordered_children_walker(n))),
        "nextSibling": each(&|n| {
            let parent = tree.ancestors_walker(n).into_iter().flatten().last();
            match parent {
                Some(parent) => node(PostOrderLayout::next_sibling(tree, n, parent)),
                None => Value::Null,
            }
        }),
        "ancestors": each(&|n| nodes(tree.ancestors_walker(n).into_iter().flatten())),
        "ancestorsFrom": pairs(&|n, ancestor| match tree.ancestors_walker_start_from_ancestor(n, ancestor) {
            Some(walker) => nodes(walker),
            None => Value::Null,
        }),
        "maybeUnit": each(&|n| node(tree.maybe_unit(n))),
        "byTag": nodes(tree.filter_nodes_by_tag(|tag| tag.0 == "a" || tag.0 == "_x")),

        "isDescendantOf": pairs(&|a, b| json!(tree.is_descendant_of(a, b))),
        "isChildOf": pairs(&|a, b| json!(tree.is_child_of(a, b))),
        "isSiblingOf": pairs(&|a, b| json!(tree.is_sibling_of(a, b))),
        "isNextSibling": pairs(&|a, b| json!(tree.is_next_sibling(a, b))),
        "couldBeAncestor": pairs(&|a, b| json!(tree.could_next_skip_or_child_be_ancestor_of(a, b))),
        "constructionOrder": pairs(&|a, b| json!(tree.construction_order_cmp(a, b) as i8)),
        "lca": pairs(&|a, b| json!(tree.lca(a, b).0)),

        "postOrder": tree.post_order_walker().map(post_order).collect::<Vec<_>>(),
        "preOrder": tree.pre_order_walker().map(pre_order).collect::<Vec<_>>(),
        "preOrderFrom": each(&|n| {
            Value::Array(tree.pre_order_walker_from(n).map(pre_order).collect())
        }),
        "eulerTour": tree.euler_tour().map(euler).collect::<Vec<_>>(),
        "eulerTourFrom": each(&|n| {
            Value::Array(tree.euler_tour_from(n).map(euler).collect())
        }),
        "eulerTourNoExtras": tree
            .euler_tour_with_filter(|tree, n| !tree.is_extra(n))
            .map(euler)
            .collect::<Vec<_>>(),
        "cursor": each(&|n| cursor_walk(tree, n)),
        "cursorTours": each(&|n| cursor_tours(tree, n)),

        "spans": spans,
        "spanOf": each(&|n| json!(spanned.get_span(n))),

        "debug": format!("{:?}", tree.get_debugger()),
        "debugAt": each(&|n| json!(format!("{:?}", tree.get_debugger_at(n)))),
        "debugSpanned": format!("{:?}", spanned.get_debugger()),
        "debugLengths": format!("{:?}", with_lens_owned.get_debugger()),
        "debugNoExtras": format!("{:?}", DebugTree::<Tree, PrettyDebuggerIgnoreExtras<Tree>>::new(tree)),
    })
}

fn path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../vectors/post_order.json")
}

/// One case on a line, so that a change shows which case moved.
fn written() -> String {
    let mut out = String::from("{\"layout\": \"post_order\", \"cases\": [\n");
    let cases = cases();
    for (at, (name, tree)) in cases.iter().enumerate() {
        out.push_str(&case(name, tree).to_string());
        out.push_str(if at + 1 == cases.len() { "\n" } else { ",\n" });
    }
    out.push_str("]}\n");
    out
}

#[test]
fn the_checked_in_vectors_are_current() {
    let written = written();
    if std::env::var_os("LINTREE_WRITE_VECTORS").is_some() {
        std::fs::write(path(), &written).unwrap();
    }
    let checked_in = std::fs::read_to_string(path()).unwrap_or_default();
    assert!(
        checked_in == written,
        "vectors/post_order.json is not what the crate answers: write it again with \
         LINTREE_WRITE_VECTORS=1 cargo test -p lintree --test vectors"
    );
}

#[test]
fn the_lca_of_two_nodes_has_both_under_it() {
    for (name, tree) in cases() {
        for a in 0..tree.len() {
            for b in 0..tree.len() {
                let (a, b) = (TreeNodeRef(a), TreeNodeRef(b));
                let lca = tree.lca(a, b);
                for n in [a, b] {
                    assert!(n == lca || tree.is_descendant_of(n, lca), "{name}: lca({a:?}, {b:?}) = {lca:?}");
                }
                // no child of the lca has both
                for child in tree.unordered_children_walker(lca) {
                    let has = |n: TreeNodeRef| n == child || tree.is_descendant_of(n, child);
                    assert!(!(has(a) && has(b)), "{name}: {child:?} is under lca({a:?}, {b:?})");
                }
            }
        }
    }
}

#[test]
fn every_walk_visits_every_node_once() {
    for (name, tree) in cases() {
        let mut pre: Vec<usize> = tree.pre_order_walker().map(|e| e.node.0).collect();
        pre.sort();
        assert_eq!(pre, (0..tree.len()).collect::<Vec<_>>(), "{name}: pre-order");
        let post: Vec<usize> = tree.post_order_walker().map(|e| e.node().0).collect();
        assert_eq!(post, (0..tree.len()).collect::<Vec<_>>(), "{name}: post-order");
    }
}

/// A walker does not hold the tree: stepped by hand, with the tree given at each step, it
/// answers what the iterator of the tree answers.
#[test]
fn a_walker_stepped_by_hand_answers_what_the_iterator_answers() {
    use lintree::layouts::post_order::{PostOrderLayoutEulerTourWalker, PostOrderLayoutPreOrderWalker};
    use lintree::{AncestorsWalker, UnorderedChildrenWalker};

    for (_, tree) in cases() {
        let mut walker = PostOrderLayoutPreOrderWalker::new(&tree);
        let mut by_hand = Vec::new();
        while let Some(event) = walker.next(&tree) {
            by_hand.push(event.node);
        }
        assert_eq!(by_hand, tree.pre_order_walker().map(|e| e.node).collect::<Vec<_>>());

        let mut walker = PostOrderLayoutEulerTourWalker::new(&tree);
        let mut steps = 0;
        while walker.next(&tree).is_some() {
            steps += 1;
        }
        assert_eq!(steps, tree.euler_tour().count());

        for n in (0..tree.len()).map(TreeNodeRef) {
            let mut walker = UnorderedChildrenWalker::new(&tree, n);
            let mut by_hand = Vec::new();
            while let Some(child) = walker.next(&tree) {
                by_hand.push(child);
            }
            assert_eq!(by_hand, tree.unordered_children_walker(n).collect::<Vec<_>>());

            let by_hand: Vec<_> = AncestorsWalker::new(n, &tree).unwrap().iter(&tree).collect();
            assert_eq!(by_hand, tree.ancestors_walker(n).into_iter().flatten().collect::<Vec<_>>());
        }
    }
}
