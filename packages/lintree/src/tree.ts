// What a linear tree is: the few things a type says about itself, and the events its
// walks give. It is the port of the traits of the Rust crate (`crates/lintree/src/lib.rs`),
// which is the reference.

import type { TreeLayout } from "./layouts/layout.js";

/** A node of a linear tree: its row. */
export type TreeNodeRef = number;

/** The rows `start..end`: `start` is in it, `end` is not. */
export interface NodeRange {
  start: TreeNodeRef;
  end: TreeNodeRef;
}

export type NodeKind = "branch" | "leaf";

/** A tree whose nodes are rows: each has a tag, and says how many children it has. */
export interface LinearTree<Tag> {
  len(): number;
  getTag(n: TreeNodeRef): Tag;
  getChildCount(n: TreeNodeRef): number;
}

/** A linear tree whose nodes also say how many nodes are under them. */
export interface WithDescendant<Tag> extends LinearTree<Tag> {
  getDescendantsCount(n: TreeNodeRef): number;
}

/**
 * A tree that says in which order its rows are: its layout. Every walk and every query
 * follows from it.
 */
export interface WalkableTree<Tag> extends WithDescendant<Tag> {
  readonly layout: TreeLayout;
}

/** A tree with nodes that a walk can leave out: a space, a comment. */
export interface WithExtra {
  isExtra(n: TreeNodeRef): boolean;
}

/** A tree whose nodes have a length in a source. */
export interface Cst<Tag> extends LinearTree<Tag> {
  getSourceLen(n: TreeNodeRef): number;
}

export type PostOrderEvent<Tag> =
  | { kind: "leaf"; node: TreeNodeRef; tag: Tag }
  | { kind: "branch"; node: TreeNodeRef; tag: Tag; childCount: number };

export interface PreOrderEvent<Tag> {
  node: TreeNodeRef;
  tag: Tag;
  /** How far the node is under the one the walk started from. */
  deep: number;
}

export interface EulerTourEvent<Tag> {
  kind: "start" | "leaf" | "end";
  node: TreeNodeRef;
  tag: Tag;
}

/** Whether `node` is in `range`. */
export function rangeContains(range: NodeRange, node: TreeNodeRef): boolean {
  return node >= range.start && node < range.end;
}

/**
 * A tree in post-order given as its columns: the tags, how many children each node has,
 * and how many nodes are under each.
 */
export class TemporalTreePostOrder<Tag> implements WalkableTree<Tag> {
  readonly layout: TreeLayout;

  constructor(
    layout: TreeLayout,
    readonly tags: readonly Tag[],
    readonly children: readonly number[],
    readonly descendants: readonly number[],
  ) {
    this.layout = layout;
  }

  len(): number {
    return this.tags.length;
  }

  getTag(n: TreeNodeRef): Tag {
    return this.tags[n] as Tag;
  }

  getChildCount(n: TreeNodeRef): number {
    return this.children[n] as number;
  }

  getDescendantsCount(n: TreeNodeRef): number {
    return this.descendants[n] as number;
  }
}
