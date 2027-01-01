// What every walkable tree answers: the walks and the queries, each one a function that
// takes the tree. In the Rust crate they are the methods the traits `LinearTree`,
// `WithDescendant`, `WalkableTree` and `WithExtra` give (`crates/lintree/src/lib.rs`).

import {
  rangeContains,
  type EulerTourEvent,
  type LinearTree,
  type NodeKind,
  type NodeRange,
  type PostOrderEvent,
  type PreOrderEvent,
  type TreeNodeRef,
  type WalkableTree,
  type WithExtra,
} from "./tree.js";

export function isEmpty<Tag>(tree: LinearTree<Tag>): boolean {
  return tree.len() === 0;
}

export function isBranch<Tag>(tree: LinearTree<Tag>, node: TreeNodeRef): boolean {
  return tree.getChildCount(node) > 0;
}

export function isLeaf<Tag>(tree: LinearTree<Tag>, node: TreeNodeRef): boolean {
  return tree.getChildCount(node) === 0;
}

export function nodeKind<Tag>(tree: LinearTree<Tag>, node: TreeNodeRef): NodeKind {
  return tree.getChildCount(node) > 0 ? "branch" : "leaf";
}

/** Every node whose tag the function accepts, in the order of the rows. */
export function* filterNodesByTag<Tag>(
  tree: LinearTree<Tag>,
  f: (tag: Tag) => boolean,
): IterableIterator<TreeNodeRef> {
  for (let node = 0; node < tree.len(); node++) {
    if (f(tree.getTag(node))) {
      yield node;
    }
  }
}

export function root<Tag>(tree: WalkableTree<Tag>): TreeNodeRef | null {
  return tree.layout.root(tree);
}

export function isRoot<Tag>(tree: WalkableTree<Tag>, n: TreeNodeRef): boolean {
  return tree.layout.isRoot(tree, n);
}

/** The rows of the nodes under `n`, or null for a node with none. `n` is not in it. */
export function getDescendantRange<Tag>(tree: WalkableTree<Tag>, n: TreeNodeRef): NodeRange | null {
  return tree.layout.getDescendantRange(tree, n);
}

/** Whether `target` is under `fromAncestor`. A node is not under itself. */
export function isDescendantOf<Tag>(
  tree: WalkableTree<Tag>,
  target: TreeNodeRef,
  fromAncestor: TreeNodeRef,
): boolean {
  return tree.layout.isDescendantOf(tree, target, fromAncestor);
}

/** -1, 0 or 1: which of the two nodes was built first. */
export function constructionOrderCmp<Tag>(tree: WalkableTree<Tag>, left: TreeNodeRef, right: TreeNodeRef): number {
  return tree.layout.constructionOrderCmp(tree, left, right);
}

export function couldNextSkipOrChildBeAncestorOf<Tag>(
  tree: WalkableTree<Tag>,
  currentNode: TreeNodeRef,
  potentialDescendant: TreeNodeRef,
): boolean {
  return tree.layout.couldNextSkipOrChildBeAncestorOf(tree, currentNode, potentialDescendant);
}

export function postOrderWalker<Tag>(tree: WalkableTree<Tag>): IterableIterator<PostOrderEvent<Tag>> {
  return tree.layout.postOrderWalker(tree);
}

export function preOrderWalker<Tag>(tree: WalkableTree<Tag>): IterableIterator<PreOrderEvent<Tag>> {
  return tree.layout.preOrderWalker(tree);
}

export function preOrderWalkerFrom<Tag>(
  tree: WalkableTree<Tag>,
  node: TreeNodeRef,
): IterableIterator<PreOrderEvent<Tag>> {
  return tree.layout.preOrderWalkerFrom(tree, node);
}

export function eulerTour<Tag>(tree: WalkableTree<Tag>): IterableIterator<EulerTourEvent<Tag>> {
  return tree.layout.eulerTour(tree);
}

/** An euler tour that leaves out a node the filter refuses, and all under it. */
export function eulerTourWithFilter<Tag, T extends WalkableTree<Tag>>(
  tree: T,
  filter: (tree: T, n: TreeNodeRef) => boolean,
): IterableIterator<EulerTourEvent<Tag>> {
  return tree.layout.eulerTourWithFilter<Tag, T>(tree, filter);
}

export function eulerTourFrom<Tag>(tree: WalkableTree<Tag>, n: TreeNodeRef): IterableIterator<EulerTourEvent<Tag>> {
  return tree.layout.eulerTourFrom(tree, n);
}

/** A child of `n`, the one the layout reaches first: not the first one written. */
export function getUnorderedFirstChild<Tag>(tree: WalkableTree<Tag>, n: TreeNodeRef): TreeNodeRef | null {
  return tree.layout.getUnorderedFirstChild(tree, n);
}

/** Skips a node and all under it: the next node of the linear walk, if there is one. */
export function skip<Tag>(tree: WalkableTree<Tag>, n: TreeNodeRef): TreeNodeRef | null {
  return tree.layout.skip(tree, n);
}

export function skipReverseWalker<Tag>(
  tree: WalkableTree<Tag>,
  source: TreeNodeRef,
  nodeCount: number,
): IterableIterator<TreeNodeRef> {
  return tree.layout.skipReverseWalker(tree, source, nodeCount);
}

/** The children of `n`, in the order the layout reaches them: not the order they are written in. */
export function* unorderedChildrenWalker<Tag>(tree: WalkableTree<Tag>, n: TreeNodeRef): IterableIterator<TreeNodeRef> {
  const range = getDescendantRange(tree, n);
  if (range === null) {
    return;
  }
  let position = getUnorderedFirstChild(tree, n);
  while (position !== null) {
    yield position;
    const next = skip(tree, position);
    if (next === null || !rangeContains(range, next)) {
      return;
    }
    position = next;
  }
}

function* ancestors<Tag>(
  tree: WalkableTree<Tag>,
  target: TreeNodeRef,
  startFrom: TreeNodeRef | null,
): IterableIterator<TreeNodeRef> {
  const start = startFrom ?? root(tree);
  if (start === null || !isDescendantOf(tree, target, start)) {
    return;
  }
  yield start;
  let current = start;
  for (;;) {
    let next: TreeNodeRef | null = null;
    for (const child of unorderedChildrenWalker(tree, current)) {
      if (child === target) {
        return;
      }
      if (isDescendantOf(tree, target, child)) {
        next = child;
        break;
      }
    }
    if (next === null) {
      throw new Error("ancestorsWalker: no child of an ancestor has the node");
    }
    current = next;
    yield current;
  }
}

/**
 * The nodes above `n`, from the root down to its parent. Null when `n` is no row of the
 * tree.
 */
export function ancestorsWalker<Tag>(tree: WalkableTree<Tag>, n: TreeNodeRef): IterableIterator<TreeNodeRef> | null {
  return n < tree.len() ? ancestors(tree, n, null) : null;
}

/**
 * The nodes above `n`, from `ancestor` down to its parent. Null when `n` is not under
 * `ancestor`.
 */
export function ancestorsWalkerStartFromAncestor<Tag>(
  tree: WalkableTree<Tag>,
  n: TreeNodeRef,
  ancestor: TreeNodeRef,
): IterableIterator<TreeNodeRef> | null {
  if (ancestor !== n && isDescendantOf(tree, n, ancestor)) {
    return ancestors(tree, n, ancestor);
  }
  return null;
}

/** The node right above `n`, or null for the root. */
function parentOf<Tag>(tree: WalkableTree<Tag>, n: TreeNodeRef): TreeNodeRef | null {
  let last: TreeNodeRef | null = null;
  for (const ancestor of ancestorsWalker(tree, n) ?? []) {
    last = ancestor;
  }
  return last;
}

export function isChildOf<Tag>(tree: WalkableTree<Tag>, target: TreeNodeRef, parent: TreeNodeRef): boolean {
  return parentOf(tree, target) === parent;
}

/** Whether the two nodes have the same parent. A node is a sibling of itself. */
export function isSiblingOf<Tag>(tree: WalkableTree<Tag>, target: TreeNodeRef, other: TreeNodeRef): boolean {
  const left = parentOf(tree, target);
  if (left === null) {
    return false;
  }
  const right = parentOf(tree, other);
  return right !== null && left === right;
}

/** Whether the two nodes are siblings that are next to each other. */
export function isNextSibling<Tag>(tree: WalkableTree<Tag>, node: TreeNodeRef, next: TreeNodeRef): boolean {
  if (!isSiblingOf(tree, node, next)) {
    return false;
  }
  const n = skip(tree, node);
  if (n !== null && n > node) {
    return n === next;
  }
  return skip(tree, next) === node;
}

/** The least common ancestor: the lowest node that has both, or is one of them. */
export function lca<Tag>(tree: WalkableTree<Tag>, left: TreeNodeRef, right: TreeNodeRef): TreeNodeRef {
  return tree.layout.lca(tree, left, right);
}

/** The one child of `n` that is no extra, or null when it has none or several. */
export function maybeUnit<Tag>(tree: WalkableTree<Tag> & WithExtra, n: TreeNodeRef): TreeNodeRef | null {
  let result: TreeNodeRef | null = null;
  for (const child of unorderedChildrenWalker(tree, n)) {
    if (tree.isExtra(child)) {
      continue;
    }
    if (result !== null) {
      return null;
    }
    result = child;
  }
  return result;
}
