// A type of your own as a linear tree: what it has to say, and what it gets. It is the
// example of the README, and of `crates/lintree/examples/walk.rs`.

import { expect, it } from "vitest";
import {
  PostOrderLayout,
  ancestorsWalker,
  debugTree,
  isDescendantOf,
  lca,
  preOrderWalker,
  prettyDebugger,
  type TreeLayout,
  type TreeNodeRef,
  type WalkableTree,
} from "../src/index.js";

/** The tree `a(b(d, e), c)` in post-order: a branch comes after its children. */
class Tree implements WalkableTree<string> {
  readonly layout: TreeLayout = PostOrderLayout;
  //              0    1    2    3    4
  readonly tags = ["d", "e", "b", "c", "a"];
  readonly children = [0, 0, 2, 0, 2];
  readonly descendants = [0, 0, 2, 0, 4];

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
}

it("gives a type that says four things its walks, its queries and its printer", () => {
  const tree = new Tree();
  const [d, e, b, c] = [0, 1, 2, 3];

  expect(debugTree(tree, prettyDebugger<string, Tree>(tree))).toBe(
    ["a [4]", "┃━b [2]", "┆ ┃━d [0]", "┆ ┗━e [1]", "┗━c [3]"].join("\n"),
  );
  expect(tree.getTag(lca(tree, d, e))).toBe("b");
  expect(tree.getTag(lca(tree, e, c))).toBe("a");
  expect(isDescendantOf(tree, d, b)).toBe(true);
  expect([...preOrderWalker(tree)].map((event) => event.tag).join("")).toBe("abdec");
  expect([...(ancestorsWalker(tree, e) ?? [])].map((n) => tree.getTag(n)).join("")).toBe("ab");
});
