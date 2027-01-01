// The post-order layout: a branch comes after its children, and the root is the last row.
// So the nodes under `n` are the rows right before it, and its last child is at `n - 1`.
// The port of `crates/lintree/src/layouts/post_order`.

import { SegmentedStack } from "../segmented_stack.js";
import type {
  EulerTourEvent,
  LinearTree,
  NodeRange,
  PostOrderEvent,
  PreOrderEvent,
  TreeNodeRef,
  WithDescendant,
} from "../tree.js";
import { lcaOf, nextSiblingOf, type TreeLayout } from "./layout.js";

function root<Tag>(tree: LinearTree<Tag>): TreeNodeRef | null {
  return tree.len() === 0 ? null : tree.len() - 1;
}

function getDescendantRange<Tag>(tree: WithDescendant<Tag>, n: TreeNodeRef): NodeRange | null {
  const d = tree.getDescendantsCount(n);
  return d > 0 ? { start: n - d, end: n } : null;
}

function isDescendantOf<Tag>(tree: WithDescendant<Tag>, node: TreeNodeRef, ancestor: TreeNodeRef): boolean {
  const range = getDescendantRange(tree, ancestor);
  return range !== null && node >= range.start && node < range.end;
}

function getUnorderedFirstChild<Tag>(tree: WithDescendant<Tag>, n: TreeNodeRef): TreeNodeRef | null {
  return tree.getChildCount(n) > 0 ? n - 1 : null;
}

function skip<Tag>(tree: WithDescendant<Tag>, n: TreeNodeRef): TreeNodeRef | null {
  if (n === 0) {
    return null;
  }
  const des = tree.getDescendantsCount(n);
  if (des > 0) {
    const sum = des + 1;
    return sum > n ? null : n - sum;
  }
  return n - 1;
}

/**
 * Puts the children of `current` in a new frame, the last one first, and gives the first
 * one: it is taken out of the frame, and the others wait there in their order.
 */
function enter<Tag>(
  tree: WithDescendant<Tag>,
  ns: SegmentedStack<TreeNodeRef, TreeNodeRef>,
  current: TreeNodeRef,
  first: TreeNodeRef,
): TreeNodeRef {
  ns.pushFrame(current);
  let child = first;
  ns.push(child);
  for (;;) {
    const nextChild = skip(tree, child);
    if (nextChild !== null && isDescendantOf(tree, nextChild, current)) {
      child = nextChild;
      ns.push(child);
    } else {
      break;
    }
  }
  return ns.pop() as TreeNodeRef;
}

function* postOrderWalker<Tag>(tree: WithDescendant<Tag>): IterableIterator<PostOrderEvent<Tag>> {
  for (let node = 0; node < tree.len(); node++) {
    const childCount = tree.getChildCount(node);
    if (childCount === 0) {
      yield { kind: "leaf", node, tag: tree.getTag(node) };
    } else {
      yield { kind: "branch", node, tag: tree.getTag(node), childCount };
    }
  }
}

function* preOrderWalkerFrom<Tag>(
  tree: WithDescendant<Tag>,
  start: TreeNodeRef,
): IterableIterator<PreOrderEvent<Tag>> {
  const ns = new SegmentedStack<TreeNodeRef, TreeNodeRef>();
  yield { node: start, tag: tree.getTag(start), deep: 0 };
  if (tree.getChildCount(start) === 0) {
    return;
  }
  let current = start;
  for (;;) {
    const child = getUnorderedFirstChild(tree, current);
    if (child !== null) {
      current = enter(tree, ns, current, child);
      yield { node: current, tag: tree.getTag(current), deep: ns.frameLen() };
      continue;
    }
    const nextSibling = ns.pop();
    if (nextSibling !== undefined) {
      current = nextSibling;
      yield { node: current, tag: tree.getTag(current), deep: ns.frameLen() };
      continue;
    }
    // nothing is left at this level: go up until a level has a node that waits
    let found: TreeNodeRef | undefined = undefined;
    while (ns.discardFrame() !== undefined && ns.frameLen() > 0) {
      found = ns.pop();
      if (found !== undefined) {
        break;
      }
    }
    if (found === undefined) {
      return;
    }
    current = found;
    yield { node: current, tag: tree.getTag(current), deep: ns.frameLen() };
  }
}

function* preOrderWalker<Tag>(tree: WithDescendant<Tag>): IterableIterator<PreOrderEvent<Tag>> {
  const start = root(tree);
  if (start !== null) {
    yield* preOrderWalkerFrom(tree, start);
  }
}

type EulerState = { at: "start" | "nextBranch"; node: TreeNodeRef } | { at: "goRight" } | { at: "end" };

/** The euler tour: with a filter, a node it refuses is left out with all under it. */
function* eulerTourOf<Tag, T extends WithDescendant<Tag>>(
  tree: T,
  start: TreeNodeRef | null,
  filter: ((tree: T, n: TreeNodeRef) => boolean) | null,
): IterableIterator<EulerTourEvent<Tag>> {
  const ns = new SegmentedStack<TreeNodeRef, TreeNodeRef>();
  let state: EulerState = start === null ? { at: "end" } : { at: "start", node: start };
  // a node that is visited: a branch starts, a leaf is a leaf
  const visit = (node: TreeNodeRef, after: EulerState): EulerTourEvent<Tag> => {
    if (tree.getDescendantsCount(node) > 0) {
      state = { at: "nextBranch", node };
      return { kind: "start", node, tag: tree.getTag(node) };
    }
    state = after;
    return { kind: "leaf", node, tag: tree.getTag(node) };
  };
  for (;;) {
    const now: EulerState = state;
    if (now.at === "end") {
      return;
    }
    if (now.at === "start") {
      if (filter !== null && !filter(tree, now.node)) {
        return;
      }
      yield visit(now.node, { at: "end" });
      continue;
    }
    if (now.at === "nextBranch") {
      const child = getUnorderedFirstChild(tree, now.node);
      if (child === null) {
        throw new Error("eulerTour: a node with descendants has no child");
      }
      const firstChild = enter(tree, ns, now.node, child);
      if (filter !== null && !filter(tree, firstChild)) {
        state = { at: "goRight" };
        continue;
      }
      yield visit(firstChild, { at: "goRight" });
      continue;
    }
    // goRight
    const nextChild = ns.pop();
    if (nextChild !== undefined) {
      if (filter !== null && !filter(tree, nextChild)) {
        continue;
      }
      yield visit(nextChild, { at: "goRight" });
      continue;
    }
    const endNode = ns.discardFrame();
    if (endNode === undefined) {
      return;
    }
    state = ns.frameLen() === 0 ? { at: "end" } : { at: "goRight" };
    yield { kind: "end", node: endNode, tag: tree.getTag(endNode) };
  }
}

function* skipReverseWalker<Tag>(
  tree: WithDescendant<Tag>,
  source: TreeNodeRef,
  nodeCount: number,
): IterableIterator<TreeNodeRef> {
  let current: TreeNodeRef | null = source;
  for (let remain = nodeCount; remain > 0; remain--) {
    if (current === null) {
      throw new Error("skipReverseWalker: more nodes were asked for than there are");
    }
    const emit: TreeNodeRef = current;
    current = skip(tree, emit);
    yield emit;
  }
}

export const PostOrderLayout: TreeLayout & { start(): TreeNodeRef } = {
  /** The first row of a tree in post-order. */
  start(): TreeNodeRef {
    return 0;
  },
  root,
  isRoot<Tag>(tree: WithDescendant<Tag>, n: TreeNodeRef): boolean {
    return tree.len() === n + 1;
  },
  getDescendantRange,
  isDescendantOf,
  postOrderWalker,
  eulerTour<Tag>(tree: WithDescendant<Tag>): IterableIterator<EulerTourEvent<Tag>> {
    return eulerTourOf<Tag, WithDescendant<Tag>>(tree, root(tree), null);
  },
  eulerTourWithFilter<Tag, T extends WithDescendant<Tag>>(
    tree: T,
    filter: (tree: T, n: TreeNodeRef) => boolean,
  ): IterableIterator<EulerTourEvent<Tag>> {
    return eulerTourOf<Tag, T>(tree, root(tree), filter);
  },
  eulerTourFrom<Tag>(tree: WithDescendant<Tag>, n: TreeNodeRef): IterableIterator<EulerTourEvent<Tag>> {
    return eulerTourOf<Tag, WithDescendant<Tag>>(tree, tree.len() > n ? n : null, null);
  },
  preOrderWalker,
  preOrderWalkerFrom,
  getUnorderedFirstChild,
  skip,
  nextSibling<Tag>(tree: WithDescendant<Tag>, n: TreeNodeRef, parent: TreeNodeRef): TreeNodeRef | null {
    return nextSiblingOf(PostOrderLayout, tree, n, parent);
  },
  couldNextSkipOrChildBeAncestorOf<Tag>(
    _tree: WithDescendant<Tag>,
    currentNode: TreeNodeRef,
    potentialDescendant: TreeNodeRef,
  ): boolean {
    return currentNode > potentialDescendant;
  },
  skipReverseWalker,
  nextUnorderedChild<Tag>(
    tree: WithDescendant<Tag>,
    parent: TreeNodeRef,
    prevChild: TreeNodeRef | null,
  ): TreeNodeRef | null {
    let nc: TreeNodeRef | null;
    if (prevChild !== null) {
      nc = skip(tree, prevChild);
      if (nc === null) {
        return null;
      }
    } else if (parent === 0) {
      return null;
    } else {
      nc = parent - 1;
    }
    return isDescendantOf(tree, nc, parent) ? nc : null;
  },
  constructionOrderCmp<Tag>(_tree: LinearTree<Tag>, left: TreeNodeRef, right: TreeNodeRef): number {
    return left < right ? -1 : left > right ? 1 : 0;
  },
  lca<Tag>(tree: WithDescendant<Tag>, left: TreeNodeRef, right: TreeNodeRef): TreeNodeRef {
    return lcaOf(PostOrderLayout, tree, left, right);
  },
};
