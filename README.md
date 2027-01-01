# lintree

A protocol for trees stored as flat arrays. In Rust and in TypeScript.

lintree does not give you a tree type. It gives you a set of traits. **You keep your own
type**, with your own storage and your own tags, and say a few things about its rows: how
many there are, the tag of a row, how many children and how many descendants it has. In
return you get the common queries, already written and tested:

- the walks: post-order, pre-order, the euler tour, the children and the ancestors of a node
- the questions: is this node under, a child of, or a sibling of that one; the range of a
  subtree; the least common ancestor of two nodes
- a cursor that goes down, right and up
- a printer that draws the tree

A linear tree has no pointers. Its nodes are rows of an array, in an order that says what
is under what. So a tree is a few columns of numbers: it can live in a `Vec`, in a slice
of a file or of a message, or in the columns of a table, and lintree reads it where it is.

## How it differs from other tree crates

The other crates are containers: each one has its own tree type that holds your data, and
you build the tree through its API.

| Crate | What it is |
| --- | --- |
| [`indextree`](https://docs.rs/indextree), [`ego-tree`](https://docs.rs/ego-tree), [`orx-tree`](https://docs.rs/orx-tree) | a tree type whose nodes sit in a vector and point to each other by index. Made to grow and to change |
| [`vectree`](https://docs.rs/vectree) | a tree type in a vector, each node with the list of its children, and pre-order and post-order iterators |
| [`tree-flat`](https://docs.rs/tree-flat) | a tree type in pre-order, with a level and a parent for each node |
| [`syntree`](https://docs.rs/syntree) | a syntax tree type, made with a builder |
| [`flat-tree`](https://docs.rs/flat-tree) | functions over indices, with no tree type, but only for a binary tree of a fixed shape |

lintree is the other way around:

- **It has no container.** The storage is yours. The traits are implemented on a type you
  already have, also on one that only borrows its bytes.
- **It stores no links.** No parent, no first child, no next sibling. A node has two
  counts, and the order of the rows says the rest.
- **The queries come with the traits.** The least common ancestor, the euler tour, the
  cursor and the printer are written once against the traits, for every type.
- **Two languages, one answer.** The Rust crate and the TypeScript package are checked
  against the same vectors, row for row.

What it does not do: it does not change a tree. A linear tree is built once, in order,
and then read. If nodes are added and removed all the time, one of the crates above is a
better choice.

## The post-order layout

A branch comes after its children, and the root is the last row. The tree `a(b(d, e), c)`:

```text
row          0  1  2  3  4
tag          d  e  b  c  a
children     0  0  2  0  2
descendants  0  0  2  0  4
```

- The nodes under a row are the rows right before it: under `b` (row 2, 2 descendants) are
  the rows `0..2`. A subtree is one run of rows.
- The last child of a row is the row before it. The sibling before a node is found by
  skipping the node and what is under it.
- So "is this under that" is a comparison of numbers, and nothing is stored but the two
  counts.

The pre-order layout is not built.

## What a type says, and what it gets

| A type says | It gets |
| --- | --- |
| how many rows it has, the tag of a row, how many children a row has | the post-order walk, the nodes of a tag |
| and how many descendants a row has, and its layout | the pre-order walk, the euler tour (whole, from a node, or with a filter), the children and the ancestors of a node, the range of a subtree, whether a node is under, a child of or a sibling of another, the least common ancestor, a cursor that goes down, right and up, and a printer of the tree |
| and which rows are extras (a space, a comment) | the walks and the printer without them, the one child that is no extra |

In Rust (`cargo run -p lintree --example walk`):

```rust
impl LinearTree for Tree {
    type Tag = char;
    fn len(&self) -> usize { self.tags.len() }
    fn is_empty(&self) -> bool { self.tags.is_empty() }
    fn get_tag(&self, n: TreeNodeRef) -> char { self.tags[n.0] }
    fn get_child_count(&self, n: TreeNodeRef) -> usize { self.children[n.0] }
}

impl WithDescendant for Tree {
    fn get_descendants_count(&self, n: TreeNodeRef) -> usize { self.descendants[n.0] }
    fn root(&self) -> Option<TreeNodeRef> { PostOrderLayout::root(self) }
    fn is_root(&self, n: TreeNodeRef) -> bool { PostOrderLayout::is_root(self, n) }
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

println!("{:?}", tree.get_debugger());
tree.lca(d, e);                  // b
tree.is_descendant_of(d, b);     // true
tree.pre_order_walker();         // a b d e c
tree.ancestors_walker(e);        // a b
```

Each walk is an `Iterator`. Behind it is a walker, a struct that keeps only its position:
it can be stepped by hand with `walker.next(&tree)`, so it can be stored without borrowing
the tree, or turned into the iterator with `walker.iter(&tree)`.

In TypeScript (`packages/lintree/test/example.test.ts`):

```ts
class Tree implements WalkableTree<string> {
  readonly layout = PostOrderLayout;
  len() { return this.tags.length; }
  getTag(n: TreeNodeRef) { return this.tags[n]; }
  getChildCount(n: TreeNodeRef) { return this.children[n]; }
  getDescendantsCount(n: TreeNodeRef) { return this.descendants[n]; }
}

debugTree(tree, prettyDebugger(tree));
lca(tree, d, e);                 // b
isDescendantOf(tree, d, b);      // true
preOrderWalker(tree);            // a b d e c
ancestorsWalker(tree, e);        // a b
```

Both print the tree the same way:

```text
a [4]
┃━b [2]
┆ ┃━d [0]
┆ ┗━e [1]
┗━c [3]
```

## The repository

| | |
| --- | --- |
| `crates/lintree` | the Rust crate, [`lintree`](https://crates.io/crates/lintree) on crates.io: the traits, the post-order layout, the walkers, the cursor, the printer, and trees with lengths and spans. A walk is an iterator |
| `packages/lintree` | the TypeScript package, [`@tagkyon/lintree`](https://www.npmjs.com/package/@tagkyon/lintree) on npm. A walk is a generator |
| `vectors/post_order.json` | what the Rust crate answers for a set of trees: every walk and every query |

**The Rust crate is the reference.** It writes the vectors, and the TypeScript package has
to answer the same, row for row and character for character. A change that moves an answer
changes the vectors in the same commit.

What the TypeScript package does not have: the queries by line and column of a source
(`visual_queries`), the free list, and the second segmented stack.

## Features of the Rust crate

With no feature the crate has no dependencies.

| Feature | What it adds | Dependency |
| --- | --- | --- |
| `visual_queries` | the module `visual_queries`: for a tree with spans and the source it was read from, the node right above or right below an offset, at the same column. Made for tests that are written inside the source they test | [`line-index`](https://docs.rs/line-index) |

It is off by default:

```toml
lintree = { version = "0.1", features = ["visual_queries"] }
```

### Tests written inside the source

A test of a parser or of a compiler has to say which node it is about. A row number or a
path from the root breaks with every change of the source. With `visual_queries` the test
points at the node: a mark on a line of its own, under the node or over it.

```text
let total = price + tax
//          ^ is an identifier
//                  ^ is an identifier
```

The test runner takes the offset of a mark and asks for the node above it:

```rust
use lintree::visual_queries::VisualQueryable;

// `MyTree` is a type of yours: `FromStr + WalkableTree + WithSpans`
let tree: VisualQueryable<MyTree> = source.parse()?;

let node = tree.up_query(offset_of_the_mark);   // the leaf `price`
let tag = node.map(|n| tree.tree.get_tag(n));
```

- `up_query` goes up line by line at the column of the offset, and `down_query` goes down,
  until a leaf is there.
- The tag says which leaves are looked through (`IsVisualQueryExtra`): a space or a
  comment. So the marks can be in comments, and two lines of marks can be one under the
  other, as above: the second one still finds `tax`.
- The answer is a `TreeNodeRef`, so every query of the tree is open from there: its
  ancestors, its siblings, the least common ancestor with the node of another mark.

The same two queries are what the up and down keys of an editor need.

## Running the checks

```bash
cargo test
cargo test --all-features
```

```bash
pnpm install
pnpm typecheck
pnpm test
```

After a change to what a walk or a query answers, write the vectors again and commit them:

```bash
LINTREE_WRITE_VECTORS=1 cargo test -p lintree --test vectors
```

## License

Apache-2.0. See [LICENSE](LICENSE).
