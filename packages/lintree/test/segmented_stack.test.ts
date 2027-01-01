// The tests of the segmented stack, as the Rust crate has them
// (`crates/lintree/src/nested_stack_next.rs`).

import { describe, expect, it } from "vitest";
import { SegmentedStack } from "../src/index.js";

describe("the segmented stack", () => {
  it("is empty when it is new", () => {
    const stack = new SegmentedStack<number, string>();
    expect(stack.isNestedEmpty()).toBe(true);
    expect(stack.isEmpty()).toBe(true);
  });

  it("pops what was pushed, the last first", () => {
    const stack = new SegmentedStack<number, null>();
    stack.pushFrame(null);
    stack.push(1);
    stack.push(2);
    expect(stack.pop()).toBe(2);
    expect(stack.pop()).toBe(1);
    expect(stack.pop()).toBeUndefined();
  });

  it("keeps the items and the value of each frame apart", () => {
    const stack = new SegmentedStack<number, string>();
    stack.pushFrame("Frame 1");
    stack.push(1);
    stack.pushFrame("Frame 2");
    stack.push(2);

    expect(stack.currentFrameData()).toBe("Frame 2");
    stack.setCurrentFrameData("Modified Frame");
    expect(stack.currentFrameData()).toBe("Modified Frame");

    expect(stack.discardFrame()).toBe("Modified Frame");
    expect(stack.currentFrameData()).toBe("Frame 1");

    expect(stack.len()).toBe(1);
    expect(stack.nestedLen()).toBe(1);
  });

  it("has a frame with no item after a frame is pushed", () => {
    const stack = new SegmentedStack<number, string>();
    stack.pushFrame("New Frame");
    expect(stack.isEmpty()).toBe(true);
    expect(stack.isNestedEmpty()).toBe(true);
  });

  it("does not pop the items of the frame under the current one", () => {
    const stack = new SegmentedStack<number, string>();
    stack.pushFrame("under");
    stack.push(1);
    stack.pushFrame("current");
    expect(stack.pop()).toBeUndefined();
    expect([...stack]).toEqual([]);
    stack.pull(1);
    expect([...stack]).toEqual([1]);
    expect(stack.asSlice()).toEqual([1]);
  });

  it("gives its items to the frame under it when it is spilled", () => {
    const stack = new SegmentedStack<number, string>();
    stack.pushFrame("under");
    stack.push(1);
    stack.pushFrame("current");
    stack.push(2);
    stack.spillFrame();
    expect(stack.frameLen()).toBe(1);
    expect(stack.asSlice()).toEqual([1, 2]);
    expect([...stack.frameIteratorReverse()]).toEqual(["under"]);
  });

  it("takes the last items of the current frame into a new one", () => {
    const stack = new SegmentedStack<number, string>();
    stack.pushFrame("caller");
    stack.push(1);
    stack.push(2);
    stack.push(3);
    stack.pushFrameWithArgs("callee", 2);
    expect(stack.asSlice()).toEqual([2, 3]);
    stack.truncate(1);
    expect(stack.asSlice()).toEqual([2]);
    stack.discardFrame();
    expect(stack.asSlice()).toEqual([1]);
  });
});
