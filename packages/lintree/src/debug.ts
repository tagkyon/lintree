// Printing a tree as text: a line for each node, in pre-order. The port of `TreeDebugger`,
// `DebugTree` and `DebuggableTree` (`crates/lintree/src/lib.rs`) and of the pretty debugger
// (`crates/lintree/src/pretty_debugger.rs`).

import { ancestorsWalker, postOrderWalker, preOrderWalker, preOrderWalkerFrom, root } from "./queries.js";
import type { PreOrderEvent, TreeNodeRef, WalkableTree, WithExtra } from "./tree.js";

/** Where a debugger writes. */
export class Output {
  text = "";

  write(text: string): void {
    this.text += text;
  }
}

/** What prints the nodes of a tree of type `T`, one at a time. */
export interface TreeDebugger<Tag, T> {
  /** Whether the node is printed. */
  filter(tree: T, evt: PreOrderEvent<Tag>): boolean;
  /** The start of a line that is under the node: a field of it. */
  pad(out: Output, evt: PreOrderEvent<Tag>, tree: T, space: number): void;
  debugField(out: Output, evt: PreOrderEvent<Tag>, tree: T, fieldName: string): void;
  debugNode(out: Output, evt: PreOrderEvent<Tag>, tree: T): void;
}

/** The parts of a debugger that are the same for most: everything but `debugNode`. */
export abstract class BaseTreeDebugger<Tag, T> implements TreeDebugger<Tag, T> {
  filter(_tree: T, _evt: PreOrderEvent<Tag>): boolean {
    return true;
  }

  pad(out: Output, evt: PreOrderEvent<Tag>, _tree: T, space: number): void {
    out.write(" ".repeat(evt.deep + space));
  }

  debugField(out: Output, evt: PreOrderEvent<Tag>, tree: T, fieldName: string): void {
    this.pad(out, evt, tree, 1);
    out.write(fieldName);
    out.write(": ");
  }

  abstract debugNode(out: Output, evt: PreOrderEvent<Tag>, tree: T): void;
}

/** A tree that says how it is printed. */
export interface DebuggableTree<Tag> extends WalkableTree<Tag> {
  startDebugger(): TreeDebugger<Tag, this>;
}

/**
 * The tree as text, or the part of it under `node`, printed by `debuggerOf`: a line for
 * each node the debugger does not filter out.
 */
export function debugTree<Tag, T extends WalkableTree<Tag>>(
  tree: T,
  debuggerOf: TreeDebugger<Tag, T>,
  node: TreeNodeRef | null = null,
): string {
  const out = new Output();
  const events = node === null ? preOrderWalker<Tag>(tree) : preOrderWalkerFrom<Tag>(tree, node);
  let counter = 0;
  for (const event of events) {
    if (!debuggerOf.filter(tree, event)) {
      continue;
    }
    if (counter !== 0) {
      out.write("\n");
    }
    debuggerOf.debugNode(out, event, tree);
    counter += 1;
  }
  return out.text;
}

/** The tree as text, printed by its own debugger. */
export function getDebugger<Tag, T extends DebuggableTree<Tag>>(tree: T): string {
  return debugTree<Tag, T>(tree, tree.startDebugger());
}

/** The part of the tree under `node`, and `node`, as text, printed by its own debugger. */
export function getDebuggerAt<Tag, T extends DebuggableTree<Tag>>(tree: T, node: TreeNodeRef): string {
  return debugTree<Tag, T>(tree, tree.startDebugger(), node);
}

/** Says which nodes count when the lines of the tree are drawn. */
export type NodeFilter<T> = (tree: T, node: TreeNodeRef) => boolean;

/** Every node counts. */
export const includeAll: NodeFilter<unknown> = () => true;

/** The extras do not count. */
export const excludeExtras: NodeFilter<WithExtra> = (tree, node) => !tree.isExtra(node);

/** How a tag is written. A tag of several lines is written on one. */
export type TagFormat<Tag> = (tag: Tag) => string;

/**
 * Prints a tree with lines that show what is under what:
 *
 * ```text
 * a [9]
 * ┃━b [2]
 * ┆ ┃━d [0]
 * ┆ ┗━e [1]
 * ┗━c [3]
 * ```
 */
export class PrettyDebuggerBase<Tag, T extends WalkableTree<Tag>> extends BaseTreeDebugger<Tag, T> {
  private isLastChild: boolean[] = [];
  private verticalLine = "┃";
  private ancestors: TreeNodeRef[] = [];

  constructor(
    tree: T,
    includeNode: NodeFilter<T>,
    private readonly formatTag: TagFormat<Tag> = (tag) => String(tag),
    private readonly leavesOut: ((tree: T, node: TreeNodeRef) => boolean) | null = null,
  ) {
    super();
    const stack: TreeNodeRef[] = [];
    for (const event of postOrderWalker<Tag>(tree)) {
      if (event.kind === "branch") {
        let lastFound = false;
        for (let at = 0; at < event.childCount; at++) {
          const item = stack.pop() as TreeNodeRef;
          if (!lastFound && includeNode(tree, item)) {
            this.isLastChild[item] = true;
            lastFound = true;
          }
        }
      }
      this.isLastChild.push(false);
      stack.push(event.node);
    }
    const top = root(tree);
    if (top !== null) {
      this.isLastChild[top] = true;
    }
  }

  override filter(tree: T, evt: PreOrderEvent<Tag>): boolean {
    return this.leavesOut === null ? true : !this.leavesOut(tree, evt.node);
  }

  /** The lines of the levels above the node: a level that goes on is drawn, one that ended is not. */
  private levels(out: Output, evt: PreOrderEvent<Tag>): void {
    const debugAncestors = this.ancestors.slice(Math.max(0, this.ancestors.length - evt.deep));
    for (let index = 1; index < evt.deep; index++) {
      out.write(this.isLastChild[debugAncestors[index] as TreeNodeRef] ? " " : "┆");
      out.write(" ");
    }
  }

  override pad(out: Output, evt: PreOrderEvent<Tag>, _tree: T, space: number): void {
    out.write("\n");
    if (evt.deep === 0) {
      out.write(this.verticalLine);
      out.write(" ");
    } else {
      this.levels(out, evt);
      out.write(this.isLastChild[evt.node] ? " " : "┆");
      out.write(" ");
      out.write(this.verticalLine);
    }
    out.write(" ".repeat(space));
  }

  override debugNode(out: Output, evt: PreOrderEvent<Tag>, tree: T): void {
    this.ancestors = [...(ancestorsWalker<Tag>(tree, evt.node) ?? [])];
    if (evt.deep > 0) {
      this.levels(out, evt);
      out.write(this.isLastChild[evt.node] ? "┗━" : `${this.verticalLine}━`);
    }
    const tag = this.formatTag(evt.tag).replaceAll("\r\n", " ").replaceAll("\n", " ");
    out.write(`${tag} [${evt.node}]`);
  }
}

/** The pretty debugger of a tree: every node is printed. */
export function prettyDebugger<Tag, T extends WalkableTree<Tag>>(
  tree: T,
  formatTag?: TagFormat<Tag>,
): PrettyDebuggerBase<Tag, T> {
  return new PrettyDebuggerBase<Tag, T>(tree, includeAll, formatTag);
}

/** The pretty debugger of a tree with extras: they are not printed, and do not count. */
export function prettyDebuggerIgnoreExtras<Tag, T extends WalkableTree<Tag> & WithExtra>(
  tree: T,
  formatTag?: TagFormat<Tag>,
): PrettyDebuggerBase<Tag, T> {
  return new PrettyDebuggerBase<Tag, T>(tree, excludeExtras, formatTag, (t, node) => t.isExtra(node));
}
