// A stack cut in frames: each frame has its own items and a value of its own. The walkers
// keep the children still to visit in it, a frame for each node they are inside of.
// The port of `crates/lintree/src/nested_stack_next.rs`.

export interface Frame<D> {
  len: number;
  data: D;
}

export class SegmentedStack<T, D> {
  items: T[] = [];
  frames: Frame<D>[] = [];

  private top(): Frame<D> {
    const frame = this.frames[this.frames.length - 1];
    if (frame === undefined) {
      throw new Error("SegmentedStack: there is no frame");
    }
    return frame;
  }

  /** The items of the current frame, the oldest first. */
  *[Symbol.iterator](): IterableIterator<T> {
    const frame = this.frames[this.frames.length - 1];
    if (frame === undefined) {
      return;
    }
    for (let at = this.items.length - frame.len; at < this.items.length; at++) {
      yield this.items[at] as T;
    }
  }

  last(): T | undefined {
    return this.items[this.items.length - 1];
  }

  /** Puts an item in the current frame. */
  push(item: T): void {
    this.items.push(item);
    this.top().len += 1;
  }

  /** Takes every item and every frame away. */
  truncateNested(): void {
    this.items.length = 0;
    this.frames.length = 0;
  }

  /** Takes the last item of the current frame, if it has one. */
  pop(): T | undefined {
    const frame = this.top();
    if (frame.len > 0) {
      frame.len -= 1;
      return this.items.pop();
    }
    return undefined;
  }

  asSlice(): T[] {
    const len = this.top().len;
    return this.items.slice(this.items.length - len);
  }

  /** The value of each frame, the current one first. */
  *frameIteratorReverse(): IterableIterator<D> {
    for (let at = this.frames.length - 1; at >= 0; at--) {
      yield (this.frames[at] as Frame<D>).data;
    }
  }

  pushFrame(data: D): void {
    this.frames.push({ len: 0, data });
  }

  /** A new frame that takes the last `arity` items of the current one. */
  pushFrameWithArgs(data: D, arity: number): void {
    this.top().len -= arity;
    this.frames.push({ len: arity, data });
  }

  /** Takes the current frame away, with its items, and gives its value. */
  discardFrame(): D | undefined {
    this.truncate(0);
    const frame = this.frames.pop();
    return frame === undefined ? undefined : frame.data;
  }

  /** Takes the current frame away and leaves its items. */
  deattachFrame(): Frame<D> | undefined {
    return this.frames.pop();
  }

  attachFrame(frame: Frame<D>): void {
    this.frames.push(frame);
  }

  /** Gives the items of the current frame to the one under it. */
  spillFrame(): void {
    const last = this.frames.pop();
    const next = this.frames.pop();
    if (last === undefined || next === undefined) {
      throw new Error("SegmentedStack: spillFrame needs two frames");
    }
    next.len = next.len + last.len;
    this.frames.push(next);
  }

  currentFrameData(): D | undefined {
    const frame = this.frames[this.frames.length - 1];
    return frame === undefined ? undefined : frame.data;
  }

  setCurrentFrameData(data: D): void {
    this.top().data = data;
  }

  /** Moves the last `n` items of the frame under the current one into the current one. */
  pull(n: number): void {
    const under = this.frames[this.frames.length - 2];
    const current = this.frames[this.frames.length - 1];
    if (under === undefined || current === undefined || under.len < n) {
      throw new Error("SegmentedStack: pull needs two frames, and n items in the one under");
    }
    under.len -= n;
    current.len += n;
  }

  isFrameStackEmpty(): boolean {
    return this.frames.length === 0;
  }

  /** How many items there are, in every frame. */
  nestedLen(): number {
    return this.items.length;
  }

  isNestedEmpty(): boolean {
    return this.items.length === 0;
  }

  /** Whether the current frame has no item. */
  isEmpty(): boolean {
    const frame = this.frames[this.frames.length - 1];
    return frame === undefined ? true : frame.len === 0;
  }

  /** How many items the current frame has. */
  len(): number {
    const frame = this.frames[this.frames.length - 1];
    return frame === undefined ? 0 : frame.len;
  }

  frameLen(): number {
    return this.frames.length;
  }

  clear(): void {
    this.truncate(0);
  }

  nestedClear(): void {
    this.frames.length = 0;
    this.items.length = 0;
  }

  /** Leaves the current frame with its first `at` items. */
  truncate(at: number): void {
    const frame = this.frames[this.frames.length - 1];
    if (frame !== undefined && at < frame.len) {
      this.items.length = this.items.length - frame.len + at;
      frame.len = at;
    }
  }
}
