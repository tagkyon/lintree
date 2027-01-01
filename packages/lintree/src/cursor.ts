// A cursor that moves in a tree in post-order a step at a time: down to the first child,
// right to the next sibling, up to the parent. The port of
// `crates/lintree/src/layouts/post_order/cursor.rs`.

import { PostOrderLayout } from "./layouts/post_order.js";
import { SegmentedStack } from "./segmented_stack.js";
import type { TreeNodeRef, WithDescendant, WithExtra } from "./tree.js";

export class PostOrderLayoutDfsCursor<Tag, T extends WithDescendant<Tag> = WithDescendant<Tag>> {
  private ns = new SegmentedStack<TreeNodeRef, TreeNodeRef>();

  currentNode(): TreeNodeRef | null {
    return this.ns.currentFrameData() ?? null;
  }

  /** Puts the cursor at `n`. It does not go above that node. */
  start(n: TreeNodeRef): void {
    this.ns.truncateNested();
    this.ns.pushFrame(n);
  }

  /** Goes to the next sibling, if there is one. */
  right(_tree: T): TreeNodeRef | null {
    if (this.ns.frameLen() <= 1) {
      return null;
    }
    const last = this.ns.discardFrame() as TreeNodeRef;
    const nextChild = this.ns.pop();
    if (nextChild !== undefined) {
      this.ns.pushFrame(nextChild);
      return nextChild;
    }
    this.ns.pushFrame(last);
    return null;
  }

  /** Brings the cursor back to `node`, or to the node it is under. */
  endTour(node: TreeNodeRef, tree: T): void {
    for (;;) {
      const frame = this.ns.discardFrame();
      if (frame === undefined) {
        throw new Error("[EndTour]: source did not exist in the frame");
      }
      if (frame === node || PostOrderLayout.isDescendantOf(tree, node, frame)) {
        this.ns.pushFrame(frame);
        return;
      }
      if (!PostOrderLayout.isDescendantOf(tree, frame, node)) {
        throw new Error("[EndTour]: invalid branch");
      }
    }
  }

  /**
   * The first child the predicate accepts. The cursor is where it was afterwards: that is
   * why it is called a tour.
   */
  tourFindChild(tree: T, predicate: (n: TreeNodeRef) => boolean): TreeNodeRef | null {
    const sourceNode = this.currentNode();
    if (sourceNode === null) {
      throw new Error("tourFindChild: the cursor was not started");
    }
    if (this.down(tree) === null) {
      return null;
    }
    const found = this.rightUntil(tree, null, predicate);
    this.endTour(sourceNode, tree);
    return found;
  }

  /** Goes right until the predicate accepts a node. The current node is asked first, unless it is `prev`. */
  rightUntil(tree: T, prev: TreeNodeRef | null, predicate: (n: TreeNodeRef) => boolean): TreeNodeRef | null {
    const currentNode = this.currentNode();
    if (currentNode === null) {
      throw new Error("rightUntil: the cursor was not started");
    }
    if (prev !== null) {
      if (prev !== currentNode && predicate(currentNode)) {
        return currentNode;
      }
    } else if (predicate(currentNode)) {
      return currentNode;
    }
    for (;;) {
      const l = this.right(tree);
      if (l === null) {
        return null;
      }
      if (predicate(l)) {
        return l;
      }
    }
  }

  /** Goes to the parent. It does not leave the node the cursor was started at. */
  up(_tree: T): TreeNodeRef | null {
    if (this.ns.frameLen() <= 1) {
      return null;
    }
    this.ns.discardFrame();
    this.ns.truncate(0);
    return this.ns.currentFrameData() ?? null;
  }

  upMost(tree: T): TreeNodeRef | null {
    let last: TreeNodeRef | null = null;
    for (let l = this.up(tree); l !== null; l = this.up(tree)) {
      last = l;
    }
    return last;
  }

  rightMost(tree: T): TreeNodeRef | null {
    let last: TreeNodeRef | null = null;
    for (let l = this.right(tree); l !== null; l = this.right(tree)) {
      last = l;
    }
    return last;
  }

  downMost(tree: T): TreeNodeRef | null {
    let last: TreeNodeRef | null = null;
    for (let l = this.down(tree); l !== null; l = this.down(tree)) {
      last = l;
    }
    return last;
  }

  /** Goes to the first child, if the current node has one. */
  down(tree: T): TreeNodeRef | null {
    const branch = this.ns.currentFrameData();
    if (branch === undefined || tree.getChildCount(branch) === 0) {
      return null;
    }
    let prevChild: TreeNodeRef | null = null;
    for (;;) {
      const next: TreeNodeRef | null = PostOrderLayout.nextUnorderedChild(tree, branch, prevChild);
      if (next === null) {
        break;
      }
      prevChild = next;
      this.ns.push(next);
    }
    const firstChild = this.ns.pop() as TreeNodeRef;
    this.ns.pushFrame(firstChild);
    return firstChild;
  }

  /**
   * Visits each child that is no extra, with the cursor on it, and gives how many there
   * were. The cursor is where it was afterwards.
   */
  tourChildrenIgnoreExtra(tree: T & WithExtra, visitor: (cursor: this, tree: T) => void): number {
    const currentNode = this.currentNode();
    if (currentNode === null) {
      throw new Error("tourChildrenIgnoreExtra: the cursor was not started");
    }
    let hits = 0;
    if (this.down(tree) !== null) {
      for (;;) {
        const child = this.currentNode() as TreeNodeRef;
        if (!tree.isExtra(child)) {
          visitor(this, tree);
          hits += 1;
        }
        if (this.right(tree) === null) {
          break;
        }
      }
    }
    this.endTour(currentNode, tree);
    return hits;
  }
}
