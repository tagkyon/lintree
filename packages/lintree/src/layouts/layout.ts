// A layout says in which order the rows of a tree are, and so how to move in it. The port
// of the trait `TreeLayout` (`crates/lintree/src/layouts/mod.rs`).

import type {
  EulerTourEvent,
  LinearTree,
  NodeRange,
  PostOrderEvent,
  PreOrderEvent,
  TreeNodeRef,
  WithDescendant,
} from "../tree.js";

export interface TreeLayout {
  root<Tag>(tree: LinearTree<Tag>): TreeNodeRef | null;
  isRoot<Tag>(tree: WithDescendant<Tag>, n: TreeNodeRef): boolean;
  /** The rows of the nodes under `n`, or null for a node with none. `n` is not in it. */
  getDescendantRange<Tag>(tree: WithDescendant<Tag>, n: TreeNodeRef): NodeRange | null;
  isDescendantOf<Tag>(tree: WithDescendant<Tag>, node: TreeNodeRef, ancestor: TreeNodeRef): boolean;

  postOrderWalker<Tag>(tree: WithDescendant<Tag>): IterableIterator<PostOrderEvent<Tag>>;
  eulerTour<Tag>(tree: WithDescendant<Tag>): IterableIterator<EulerTourEvent<Tag>>;
  /** An euler tour that leaves out a node the filter refuses, and all under it. */
  eulerTourWithFilter<Tag, T extends WithDescendant<Tag>>(
    tree: T,
    filter: (tree: T, n: TreeNodeRef) => boolean,
  ): IterableIterator<EulerTourEvent<Tag>>;
  eulerTourFrom<Tag>(tree: WithDescendant<Tag>, n: TreeNodeRef): IterableIterator<EulerTourEvent<Tag>>;
  preOrderWalker<Tag>(tree: WithDescendant<Tag>): IterableIterator<PreOrderEvent<Tag>>;
  preOrderWalkerFrom<Tag>(tree: WithDescendant<Tag>, node: TreeNodeRef): IterableIterator<PreOrderEvent<Tag>>;

  /** A child of `n`, the one the layout reaches first: not the first one written. */
  getUnorderedFirstChild<Tag>(tree: WithDescendant<Tag>, n: TreeNodeRef): TreeNodeRef | null;
  /** Skips a node and all under it: the next node of the linear walk, if there is one. */
  skip<Tag>(tree: WithDescendant<Tag>, n: TreeNodeRef): TreeNodeRef | null;
  nextSibling<Tag>(tree: WithDescendant<Tag>, n: TreeNodeRef, parent: TreeNodeRef): TreeNodeRef | null;
  /**
   * Whether, after a skip from `currentNode`, the node it gives could still be an ancestor
   * of `potentialDescendant`.
   */
  couldNextSkipOrChildBeAncestorOf<Tag>(
    tree: WithDescendant<Tag>,
    currentNode: TreeNodeRef,
    potentialDescendant: TreeNodeRef,
  ): boolean;
  /**
   * Starts at `source` and goes on with `skip`, in reverse order, for `nodeCount` nodes.
   * With the children `a`, `b`, `c`, `skipReverseWalker(c, 2)` gives `c` and `b`.
   */
  skipReverseWalker<Tag>(
    tree: WithDescendant<Tag>,
    source: TreeNodeRef,
    nodeCount: number,
  ): IterableIterator<TreeNodeRef>;
  /** Start with `null`, and give back what it answered to get the next child. */
  nextUnorderedChild<Tag>(
    tree: WithDescendant<Tag>,
    parent: TreeNodeRef,
    prevChild: TreeNodeRef | null,
  ): TreeNodeRef | null;
  /** -1, 0 or 1: which of the two nodes was built first. */
  constructionOrderCmp<Tag>(tree: LinearTree<Tag>, left: TreeNodeRef, right: TreeNodeRef): number;
  /** The least common ancestor: the lowest node that has both, or is one of them. */
  lca<Tag>(tree: WithDescendant<Tag>, left: TreeNodeRef, right: TreeNodeRef): TreeNodeRef;
}

/** What a layout answers with what it already has: `nextSibling` of any layout. */
export function nextSiblingOf<Tag>(
  layout: TreeLayout,
  tree: WithDescendant<Tag>,
  n: TreeNodeRef,
  parent: TreeNodeRef,
): TreeNodeRef | null {
  const next = layout.skip(tree, n);
  if (next !== null && layout.isDescendantOf(tree, next, parent)) {
    return next;
  }
  return null;
}

/** The least common ancestor, for any layout: it goes down from the root. */
export function lcaOf<Tag>(
  layout: TreeLayout,
  tree: WithDescendant<Tag>,
  a: TreeNodeRef,
  b: TreeNodeRef,
): TreeNodeRef {
  const order = layout.constructionOrderCmp(tree, a, b);
  if (order === 0) {
    return a;
  }
  // `left` is the one that was built last
  const left = order < 0 ? b : a;
  const right = order < 0 ? a : b;
  if (layout.isDescendantOf(tree, right, left)) {
    return left;
  }
  const top = layout.root(tree);
  if (top === null) {
    throw new Error("lca: the tree is empty");
  }
  let prevAncestor: TreeNodeRef = top;
  for (;;) {
    const firstChild: TreeNodeRef | null = layout.getUnorderedFirstChild(tree, prevAncestor);
    if (firstChild === null) {
      throw new Error("lca: a node that has one of the two has no child");
    }
    // the child of `prevAncestor` that has both nodes, if one does
    let lower: TreeNodeRef | null = null;
    let maybeNextAncestor: TreeNodeRef = firstChild;
    for (;;) {
      if (layout.isDescendantOf(tree, left, maybeNextAncestor)) {
        if (layout.isDescendantOf(tree, right, maybeNextAncestor)) {
          lower = maybeNextAncestor;
        }
        break;
      }
      const maybeSibling: TreeNodeRef | null = layout.nextSibling(tree, maybeNextAncestor, prevAncestor);
      if (maybeSibling === null || !layout.couldNextSkipOrChildBeAncestorOf(tree, maybeSibling, left)) {
        break;
      }
      maybeNextAncestor = maybeSibling;
    }
    if (lower === null) {
      return prevAncestor;
    }
    prevAncestor = lower;
  }
}
