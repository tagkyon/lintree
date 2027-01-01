// Trees whose nodes are at a place in a source: a tree with the length of each node, and a
// tree with the span of each node. The port of `crates/lintree/src/length_tree.rs` and
// `crates/lintree/src/spanned_tree.rs`.

import { BaseTreeDebugger, type DebuggableTree, type Output, type TreeDebugger } from "./debug.js";
import type { TreeLayout } from "./layouts/layout.js";
import { postOrderWalker } from "./queries.js";
import type { PostOrderEvent, PreOrderEvent, TreeNodeRef, WalkableTree, WithExtra } from "./tree.js";

/** Where a node is in the source: `[start, end]`, `end` is not in it. */
export type Span = [number, number];

/** A tree that says where each of its nodes is in the source. */
export interface WithSpans {
  getSpan(node: TreeNodeRef): Span;
}

export function getSpanAsRange(tree: WithSpans, node: TreeNodeRef): { start: number; end: number } {
  const span = tree.getSpan(node);
  return { start: span[0], end: span[1] };
}

/** What wraps another tree and answers as it does. */
abstract class Wrapped<Tag, T extends WalkableTree<Tag>> implements WalkableTree<Tag> {
  constructor(readonly inner: T) {}

  get layout(): TreeLayout {
    return this.inner.layout;
  }

  len(): number {
    return this.inner.len();
  }

  getTag(n: TreeNodeRef): Tag {
    return this.inner.getTag(n);
  }

  getChildCount(n: TreeNodeRef): number {
    return this.inner.getChildCount(n);
  }

  getDescendantsCount(n: TreeNodeRef): number {
    return this.inner.getDescendantsCount(n);
  }
}

/**
 * A post-order walk of a tree with lengths that knows, at each node, where it is in the
 * source: `getCurrentSpan` after each step.
 */
export class SpannedDFSPostOrderWalker<Tag> implements IterableIterator<PostOrderEvent<Tag>> {
  private start = 0;
  private startStack: number[] = [];
  private currentSpan: Span = [0, 0];

  constructor(
    private readonly walker: Iterator<PostOrderEvent<Tag>>,
    private readonly lens: ArrayLike<number>,
  ) {}

  getCurrentSpan(): Span {
    return this.currentSpan;
  }

  next(): IteratorResult<PostOrderEvent<Tag>> {
    const step = this.walker.next();
    if (step.done === true) {
      return { done: true, value: undefined };
    }
    const event = step.value;
    const len = this.lens[event.node] as number;
    if (event.kind === "leaf") {
      const start = this.start;
      const end = start + len;
      this.startStack.push(start);
      this.start = end;
      this.currentSpan = [start, end];
    } else {
      // a branch starts where its first child does
      let start = 0;
      for (let at = 0; at < event.childCount; at++) {
        start = this.startStack.pop() as number;
      }
      this.startStack.push(start);
      this.currentSpan = [start, start + len];
    }
    return { done: false, value: event };
  }

  [Symbol.iterator](): this {
    return this;
  }
}

/** A tree with the length of each node in the source. */
export class LengthTree<Tag, T extends WalkableTree<Tag>> extends Wrapped<Tag, T> {
  constructor(
    inner: T,
    readonly lens: ArrayLike<number>,
  ) {
    super(inner);
  }

  spannedPostOrderWalker(): SpannedDFSPostOrderWalker<Tag> {
    return new SpannedDFSPostOrderWalker<Tag>(postOrderWalker<Tag>(this), this.lens);
  }

  /** The span of each node, by its row. */
  getSpans(): Span[] {
    const result: Span[] = [];
    const walker = this.spannedPostOrderWalker();
    while (walker.next().done !== true) {
      result.push(walker.getCurrentSpan());
    }
    return result;
  }

  /** Prints each node as the debugger of the tree inside does, and then where it is: `0..3`. */
  startDebugger(
    this: LengthTree<Tag, T & DebuggableTree<Tag>>,
  ): TreeDebugger<Tag, LengthTree<Tag, T & DebuggableTree<Tag>>> {
    const spans = this.getSpans();
    const inner = this.inner.startDebugger();
    return new (class extends BaseTreeDebugger<Tag, LengthTree<Tag, T & DebuggableTree<Tag>>> {
      debugNode(out: Output, evt: PreOrderEvent<Tag>, tree: LengthTree<Tag, T & DebuggableTree<Tag>>): void {
        inner.debugNode(out, evt, tree.inner);
        const span = spans[evt.node] as Span;
        out.write(` ${span[0]}..${span[1]}`);
      }
    })();
  }
}

/** A tree with the span of each node in the source. */
export class GenericSpannedTree<Tag, T extends WalkableTree<Tag>> extends Wrapped<Tag, T> implements WithSpans {
  constructor(
    inner: T,
    readonly spans: ArrayLike<Span>,
  ) {
    super(inner);
  }

  getSpan(node: TreeNodeRef): Span {
    return this.spans[node] as Span;
  }

  /** Whether the node is an extra of the tree inside. */
  isExtra(this: GenericSpannedTree<Tag, T & WithExtra>, n: TreeNodeRef): boolean {
    return this.inner.isExtra(n);
  }

  /** Prints each node as the debugger of the tree inside does, and its span as a field under it. */
  startDebugger(
    this: GenericSpannedTree<Tag, T & DebuggableTree<Tag>>,
  ): TreeDebugger<Tag, GenericSpannedTree<Tag, T & DebuggableTree<Tag>>> {
    const inner = this.inner.startDebugger();
    type Self = GenericSpannedTree<Tag, T & DebuggableTree<Tag>>;
    const debuggerOf: TreeDebugger<Tag, Self> = {
      filter: (tree, evt) => inner.filter(tree.inner, evt),
      pad: (out, evt, tree, space) => inner.pad(out, evt, tree.inner, space),
      debugField: (out, evt, tree, fieldName) => inner.debugField(out, evt, tree.inner, fieldName),
      debugNode: (out, evt, tree) => {
        inner.debugNode(out, evt, tree.inner);
        inner.debugField(out, evt, tree.inner, "span");
        const span = tree.getSpan(evt.node);
        out.write(`[${span[0]}, ${span[1]}]`);
      },
    };
    return debuggerOf;
  }
}

/** A spanned tree whose spans are an array. */
export type SpannedTree<Tag, T extends WalkableTree<Tag>> = GenericSpannedTree<Tag, T>;
