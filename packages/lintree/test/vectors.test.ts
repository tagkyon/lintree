// The package has to answer what the Rust crate answers. `vectors/post_order.json` is
// written by the crate (`crates/lintree/tests/vectors.rs`): for a set of trees, every walk
// and every query. Each is asked again here, and compared.

import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import {
  GenericSpannedTree,
  LengthTree,
  PostOrderLayout,
  PostOrderLayoutDfsCursor,
  ancestorsWalker,
  ancestorsWalkerStartFromAncestor,
  constructionOrderCmp,
  couldNextSkipOrChildBeAncestorOf,
  debugTree,
  eulerTour,
  eulerTourFrom,
  eulerTourWithFilter,
  filterNodesByTag,
  getDebugger,
  getDebuggerAt,
  getDescendantRange,
  getUnorderedFirstChild,
  isChildOf,
  isDescendantOf,
  isLeaf,
  isNextSibling,
  isRoot,
  isSiblingOf,
  lca,
  maybeUnit,
  nodeKind,
  postOrderWalker,
  preOrderWalker,
  preOrderWalkerFrom,
  prettyDebugger,
  prettyDebuggerIgnoreExtras,
  root,
  skip,
  skipReverseWalker,
  unorderedChildrenWalker,
  type DebuggableTree,
  type Span,
  type TreeDebugger,
  type TreeLayout,
  type TreeNodeRef,
  type WithExtra,
} from "../src/index.js";

/** A tree in post-order. A node whose tag starts with `_` is an extra. */
class Tree implements DebuggableTree<string>, WithExtra {
  readonly layout: TreeLayout = PostOrderLayout;

  constructor(
    readonly tags: string[],
    readonly children: number[],
    readonly descendants: number[],
  ) {}

  len(): number {
    return this.tags.length;
  }

  getTag(n: TreeNodeRef): string {
    return this.tags[n] as string;
  }

  getChildCount(n: TreeNodeRef): number {
    return this.children[n] as number;
  }

  getDescendantsCount(n: TreeNodeRef): number {
    return this.descendants[n] as number;
  }

  isExtra(n: TreeNodeRef): boolean {
    return this.getTag(n).startsWith("_");
  }

  startDebugger(): TreeDebugger<string, this> {
    return prettyDebugger<string, this>(this);
  }
}

interface Case {
  name: string;
  tags: string[];
  children: number[];
  descendants: number[];
  lens: number[];
  [answer: string]: unknown;
}

const file = new URL("../../../vectors/post_order.json", import.meta.url);
const vectors = JSON.parse(readFileSync(file, "utf8")) as { layout: string; cases: Case[] };

/** Every node of the tree, walked with the cursor: down where it can, then right, then up. */
function cursorWalk(tree: Tree, from: TreeNodeRef): [string, number][] {
  const cursor = new PostOrderLayoutDfsCursor<string, Tree>();
  cursor.start(from);
  const steps: [string, number][] = [["start", from]];
  walk: for (;;) {
    const down = cursor.down(tree);
    if (down !== null) {
      steps.push(["down", down]);
      continue;
    }
    for (;;) {
      const right = cursor.right(tree);
      if (right !== null) {
        steps.push(["right", right]);
        continue walk;
      }
      const up = cursor.up(tree);
      if (up === null) {
        break walk;
      }
      steps.push(["up", up]);
    }
  }
  return steps;
}

/** The tours of the cursor from a node, and how far it goes in each direction. */
function cursorTours(tree: Tree, from: TreeNodeRef): Record<string, unknown> {
  const cursor = new PostOrderLayoutDfsCursor<string, Tree>();
  cursor.start(from);
  const found = cursor.tourFindChild(tree, (child) => !tree.isExtra(child));
  const afterFind = cursor.currentNode();
  const visited: TreeNodeRef[] = [];
  const hits = cursor.tourChildrenIgnoreExtra(tree, (at) => {
    visited.push(at.currentNode() as TreeNodeRef);
  });
  const afterChildren = cursor.currentNode();
  const downMost = cursor.downMost(tree);
  const rightMost = cursor.rightMost(tree);
  const other = new PostOrderLayoutDfsCursor<string, Tree>();
  other.start(from);
  const first = other.down(tree);
  const rightUntilALeaf = first === null ? null : other.rightUntil(tree, first, (n) => isLeaf(tree, n));
  const upMost = cursor.upMost(tree);
  return { found, afterFind, visited, hits, afterChildren, downMost, rightMost, rightUntilALeaf, upMost };
}

function answers(tree: Tree, lens: number[]): Record<string, unknown> {
  const all = tree.tags.map((_, n) => n);
  const each = <V>(f: (n: TreeNodeRef) => V): V[] => all.map(f);
  const pairs = <V>(f: (a: TreeNodeRef, b: TreeNodeRef) => V): V[][] => all.map((a) => all.map((b) => f(a, b)));
  const list = <V>(walk: Iterable<V> | null): V[] | null => (walk === null ? null : [...walk]);

  const withLens = new LengthTree<string, Tree>(tree, lens);
  const spans: Span[] = withLens.getSpans();
  const spanned = new GenericSpannedTree<string, Tree>(tree, spans);

  return {
    root: root(tree),
    isRoot: each((n) => isRoot(tree, n)),
    nodeKind: each((n) => nodeKind(tree, n)),
    descendantRange: each((n) => {
      const range = getDescendantRange(tree, n);
      return range === null ? null : [range.start, range.end];
    }),
    firstChild: each((n) => getUnorderedFirstChild(tree, n)),
    skip: each((n) => skip(tree, n)),
    skipReverse: each((n) => {
      let count = 1;
      for (let at = skip(tree, n); at !== null; at = skip(tree, at)) {
        count += 1;
      }
      return [...skipReverseWalker(tree, n, count)];
    }),
    childrenOf: each((n) => [...unorderedChildrenWalker(tree, n)]),
    nextSibling: each((n) => {
      const parent = (list(ancestorsWalker(tree, n)) ?? []).at(-1);
      return parent === undefined ? null : tree.layout.nextSibling(tree, n, parent);
    }),
    ancestors: each((n) => list(ancestorsWalker(tree, n))),
    ancestorsFrom: pairs((n, ancestor) => list(ancestorsWalkerStartFromAncestor(tree, n, ancestor))),
    maybeUnit: each((n) => maybeUnit(tree, n)),
    byTag: [...filterNodesByTag(tree, (tag) => tag === "a" || tag === "_x")],

    isDescendantOf: pairs((a, b) => isDescendantOf(tree, a, b)),
    isChildOf: pairs((a, b) => isChildOf(tree, a, b)),
    isSiblingOf: pairs((a, b) => isSiblingOf(tree, a, b)),
    isNextSibling: pairs((a, b) => isNextSibling(tree, a, b)),
    couldBeAncestor: pairs((a, b) => couldNextSkipOrChildBeAncestorOf(tree, a, b)),
    constructionOrder: pairs((a, b) => constructionOrderCmp(tree, a, b)),
    lca: pairs((a, b) => lca(tree, a, b)),

    postOrder: [...postOrderWalker(tree)],
    preOrder: [...preOrderWalker(tree)],
    preOrderFrom: each((n) => [...preOrderWalkerFrom(tree, n)]),
    eulerTour: [...eulerTour(tree)],
    eulerTourFrom: each((n) => [...eulerTourFrom(tree, n)]),
    eulerTourNoExtras: [...eulerTourWithFilter<string, Tree>(tree, (t, n) => !t.isExtra(n))],
    cursor: each((n) => cursorWalk(tree, n)),
    cursorTours: each((n) => cursorTours(tree, n)),

    spans,
    spanOf: each((n) => spanned.getSpan(n)),

    debug: getDebugger<string, Tree>(tree),
    debugAt: each((n) => getDebuggerAt<string, Tree>(tree, n)),
    debugSpanned: debugTree<string, GenericSpannedTree<string, Tree>>(spanned, spanned.startDebugger()),
    debugLengths: debugTree<string, LengthTree<string, Tree>>(withLens, withLens.startDebugger()),
    debugNoExtras: debugTree<string, Tree>(tree, prettyDebuggerIgnoreExtras<string, Tree>(tree)),
  };
}

describe("the post-order layout answers what the Rust crate does", () => {
  it("has the vectors of this layout", () => {
    expect(vectors.layout).toBe("post_order");
    expect(vectors.cases.length).toBeGreaterThan(0);
  });

  for (const c of vectors.cases) {
    describe(c.name, () => {
      const tree = new Tree(c.tags, c.children, c.descendants);
      const given = answers(tree, c.lens);

      it("answers every key of the vectors, and no other", () => {
        const asked = ["name", "tags", "children", "descendants", "lens", ...Object.keys(given)].sort();
        expect(asked).toEqual(Object.keys(c).sort());
      });

      for (const key of Object.keys(given)) {
        it(key, () => {
          expect(given[key]).toEqual(c[key]);
        });
      }
    });
  }
});

describe("the least common ancestor", () => {
  for (const c of vectors.cases) {
    it(`has both nodes under it, and no child of it has both: ${c.name}`, () => {
      const tree = new Tree(c.tags, c.children, c.descendants);
      const has = (top: TreeNodeRef, n: TreeNodeRef): boolean => n === top || isDescendantOf(tree, n, top);
      for (let a = 0; a < tree.len(); a++) {
        for (let b = 0; b < tree.len(); b++) {
          const top = lca(tree, a, b);
          expect(has(top, a) && has(top, b)).toBe(true);
          for (const child of unorderedChildrenWalker(tree, top)) {
            expect(has(child, a) && has(child, b)).toBe(false);
          }
        }
      }
    });
  }
});
