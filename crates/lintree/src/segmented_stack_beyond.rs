/// A frame is a window `[start, end)` into the shared `items` vector.
#[derive(Debug, Clone)]
pub struct Frame<D> {
    start: usize,
    end: usize,
    pub data: D,
}

impl<D> Frame<D> {
    #[inline(always)]
    fn new(start: usize, end: usize, data: D) -> Self {
        debug_assert!(start <= end);
        Frame { start, end, data }
    }
    /// Number of items in this frame.
    #[inline(always)]
    pub fn len(&self) -> usize {
        self.end - self.start
    }
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }
    /// Index of the first item of this frame in the shared item vector.
    #[inline(always)]
    pub fn start(&self) -> usize {
        self.start
    }
    /// Index one past the last item of this frame in the shared item vector.
    #[inline(always)]
    pub fn end(&self) -> usize {
        self.end
    }
}

#[derive(Debug, Clone)]
pub struct SegmentedStackBeyond<T, D> {
    pub items: Vec<T>,
    pub frames: Vec<Frame<D>>,
}

impl<'a, T, D> IntoIterator for &'a SegmentedStackBeyond<T, D> {
    type Item = &'a T;
    type IntoIter = core::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        if let Some(f) = self.frames.last() {
            self.items[f.start..f.end].iter()
        } else {
            core::slice::Iter::default()
        }
    }
}
impl<T, D> Default for SegmentedStackBeyond<T, D> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T, D> SegmentedStackBeyond<T, D> {
    // Create a new NestedStack
    pub fn new() -> Self {
        SegmentedStackBeyond {
            items: Default::default(),
            frames: Default::default(),
        }
    }
    pub fn with_capacity(base_stack: usize, frame_stack: usize) -> Self {
        SegmentedStackBeyond {
            items: Vec::with_capacity(base_stack),
            frames: Vec::with_capacity(frame_stack),
        }
    }
    //lift item from previous segments
    pub fn lift(&mut self, arity: usize) {
        //segment should be empty
        debug_assert!(self.is_empty());
        let mut last = self.frames.pop().unwrap();
        let mut prev = self.frames.pop().unwrap();
        debug_assert!(prev.end - prev.start >= arity, "prev frame should have enough items");
        prev.end -= arity;
        self.frames.push(prev);
        last.start -= arity;
        self.frames.push(last);
    }
    
    pub fn last_mut(&mut self) -> Option<&mut T> {
        self.items.last_mut()
    }
    pub fn last(&self) -> Option<&T> {
        self.items.last()
    }
    #[inline(always)]
    // Push an element onto the stack
    pub fn push(&mut self, item: T) {
        self.items.push(item);
        self.frames.last_mut().unwrap().end += 1;
    }
    #[inline(always)]
    // Remove every item and every frame
    pub fn truncate_nested(&mut self) {
        self.items.truncate(0);
        self.frames.truncate(0);
    }

    #[inline(always)]
    // Pop an element from the stack
    pub fn pop(&mut self) -> Option<T> {
        let frame = self.frames.last_mut().unwrap();
        if frame.end > frame.start {
            frame.end -= 1;
            self.items.pop()
        } else {
            None
        }
    }
    pub fn as_slice(&self) -> &[T] {
        let frame = self.frames.last().unwrap();
        &self.items[frame.start..frame.end]
    }
    pub fn as_slice_mut(&mut self) -> &mut [T] {
        let frame = self.frames.last().unwrap();
        let (start, end) = (frame.start, frame.end);
        &mut self.items[start..end]
    }
    pub fn frame_iterator_reverse(&self) -> impl Iterator<Item = &D> {
        self.frames.iter().rev().map(|frame| &frame.data)
    }
    #[inline(always)]
    // Create a new frame
    pub fn push_frame(&mut self, data: D) {
        let at = self.items.len();
        self.frames.push(Frame::new(at, at, data));
    }
    #[inline(always)]
    pub fn push_frame_with_args(&mut self, data: D, arity: usize) {
        let prev = self.frames.last_mut().unwrap();
        debug_assert!(prev.len() >= arity);
        prev.end -= arity;
        let start = prev.end;
        self.frames.push(Frame::new(start, start + arity, data));
    }

    #[inline(always)]
    pub fn push_frame_default(&mut self)
    where
        D: Default,
    {
        self.push_frame(D::default());
    }
    #[inline(always)]
    // Remove the current frame
    pub fn discard_frame(&mut self) -> Option<D> {
        self.truncate(0);
        if let Some(frame) = self.frames.pop() {
            Some(frame.data)
        } else {
            None
        }
    }
    #[inline(always)]
    // Detach the current frame (its items stay in the item vector)
    pub fn deattach_frame(&mut self) -> Option<Frame<D>> {
        self.frames.pop()
    }
    #[inline(always)]
    // Attach a previously detached frame on top of the item vector.
    // The frame keeps its length but is re-based onto the current top of `items`.
    pub fn attach_frame(&mut self, f: Frame<D>) {
        let len = f.len();
        let end = self.items.len();
        self.frames.push(Frame::new(end - len, end, f.data));
    }
    pub fn spill_frame(&mut self) {
        let last = self.frames.pop().unwrap();
        let mut next = self.frames.pop().unwrap();
        debug_assert_eq!(next.end, last.start);
        next.end = last.end;
        self.frames.push(next);
    }
    // Access current frame data
    #[inline(always)]
    pub fn current_frame_data(&self) -> Option<&D> {
        self.frames.last().map(|x| &x.data)
    }
    #[inline(always)]
    pub fn current_frame_data_mut(&mut self) -> Option<&mut D> {
        self.frames.last_mut().map(|x| &mut x.data)
    }
    pub fn set_current_frame_data(&mut self, data: D) {
        self.frames.last_mut().unwrap().data = data;
    }
    /// Moves `n` items from the previous stack frame into the current (top) frame.
    ///
    /// In a segmented stack architecture, each frame is a window `[start, end)`
    /// into the shared item vector. This function transfers ownership of `n`
    /// items from the frame immediately below the current frame to the current
    /// frame, effectively "pulling up" values so they become accessible to the
    /// currently executing function.
    ///
    /// # Use Case
    ///
    /// This is typically used when a function needs to access values that were
    /// left on the caller's stack frame (the previous segment). Common scenarios
    /// include:
    /// - Function prologues that capture closure environment variables
    /// - Implementing `call-with-current-continuation` (call/cc) semantics
    /// - Stack stitching where arguments need to be lifted to the new segment
    ///
    /// # Arguments
    ///
    /// * `n` - The number of items to transfer from the previous frame to the
    ///         current frame. Must be ≤ the length of the previous frame.
    ///
    /// # Preconditions
    ///
    /// - At least two frames must exist in the stack (`self.frames.len() >= 2`)
    /// - The previous frame (second-last) must contain at least `n` items
    /// - The two frames must be adjacent (`prev.end == current.start`)
    ///
    /// # Postconditions
    ///
    /// - `prev.end` decreases by `n`
    /// - `current.start` decreases by `n` (so it stays adjacent to `prev.end`)
    /// - The items themselves remain in the same memory locations; only the
    ///   frame boundaries shift
    ///
    /// # Panics
    ///
    /// Debug builds will panic if preconditions are violated. Release builds may
    /// silently corrupt the stack if invariants are not maintained.
    ///
    /// # Example
    ///
    /// ```ignore
    /// // Before: Frame 0 = [0, 5), Frame 1 (current) = [5, 7)
    /// stack.pull(3);
    /// // After:  Frame 0 = [0, 2), Frame 1 = [2, 7)
    /// ```
    pub fn pull(&mut self, n: usize) {
        let frame_len = self.frames.len();
        debug_assert!(frame_len >= 2);
        debug_assert!(self.frames[frame_len - 2].len() >= n);
        debug_assert_eq!(
            self.frames[frame_len - 2].end,
            self.frames[frame_len - 1].start
        );
        self.frames[frame_len - 2].end -= n;
        self.frames[frame_len - 1].start -= n;
    }
    pub fn is_frame_stack_empty(&self) -> bool {
        self.frames.is_empty()
    }
    // Get the total number of elements in the stack
    pub fn nested_len(&self) -> usize {
        self.items.len()
    }
    // Check whether the whole item vector is empty
    pub fn is_nested_empty(&self) -> bool {
        self.items.is_empty()
    }
    // Check if the current frame is empty
    pub fn is_empty(&self) -> bool {
        self.frames.last().map(|f| f.is_empty()).unwrap_or(true)
    }
    //get the current frame len
    pub fn len(&self) -> usize {
        self.frames.last().map(|x| x.len()).unwrap_or_default()
    }
    pub fn frame_len(&self) -> usize {
        self.frames.len()
    }
    pub fn clear(&mut self) {
        self.truncate(0)
    }
    pub fn nested_clear(&mut self) {
        self.frames.clear();
        self.items.clear();
    }

    #[inline(always)]
    pub fn truncate(&mut self, at: usize) {
        if let Some(current_frame) = self.frames.last_mut() {
            if at < current_frame.len() {
                let new_end = current_frame.start + at;
                self.items.truncate(new_end);
                current_frame.end = new_end;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_nested_stack() {
        let stack: SegmentedStackBeyond<i32, String> = SegmentedStackBeyond::new();
        assert!(stack.is_nested_empty());
        assert!(stack.is_empty());
    }

    #[test]
    fn test_push_pop() {
        let mut stack: SegmentedStackBeyond<u32, ()> = SegmentedStackBeyond::new();
        stack.push_frame_default();
        stack.push(1);
        stack.push(2);
        assert_eq!(stack.pop(), Some(2));
        assert_eq!(stack.pop(), Some(1));
        assert_eq!(stack.pop(), None);
    }

    #[test]
    fn test_frames() {
        let mut stack = SegmentedStackBeyond::new();
        stack.push_frame("Frame 1".to_string());
        stack.push(1);
        stack.push_frame("Frame 2".to_string());
        stack.push(2);

        assert_eq!(stack.current_frame_data(), Some(&"Frame 2".to_string()));
        *stack.current_frame_data_mut().unwrap() = "Modified Frame".to_string();
        assert_eq!(
            stack.current_frame_data(),
            Some(&"Modified Frame".to_string())
        );

        assert_eq!(stack.discard_frame(), Some("Modified Frame".to_string()));
        assert_eq!(stack.current_frame_data(), Some(&"Frame 1".to_string()));

        assert_eq!(stack.len(), 1);
        assert_eq!(stack.nested_len(), 1);
    }

    #[test]
    fn test_empty_checks() {
        let mut stack = SegmentedStackBeyond::<i32, String>::new();
        assert!(stack.is_empty());
        assert!(stack.is_nested_empty());

        stack.push_frame("New Frame".to_string());
        assert!(stack.is_empty());
        assert!(stack.is_nested_empty());
    }

    #[test]
    fn test_frame_bounds() {
        let mut stack: SegmentedStackBeyond<u32, ()> = SegmentedStackBeyond::new();
        stack.push_frame_default();
        stack.push(1);
        stack.push(2);
        stack.push(3);
        stack.push_frame_with_args((), 2);

        assert_eq!(stack.frames[0].start(), 0);
        assert_eq!(stack.frames[0].end(), 1);
        assert_eq!(stack.frames[1].start(), 1);
        assert_eq!(stack.frames[1].end(), 3);
        assert_eq!(stack.as_slice(), &[2, 3]);
    }

    #[test]
    fn test_pull() {
        let mut stack: SegmentedStackBeyond<u32, ()> = SegmentedStackBeyond::new();
        stack.push_frame_default();
        for i in 1..=5 {
            stack.push(i);
        }
        stack.push_frame_default();
        stack.push(6);

        stack.pull(3);
        assert_eq!(stack.frames[0].end(), 2);
        assert_eq!(stack.frames[1].start(), 2);
        assert_eq!(stack.as_slice(), &[3, 4, 5, 6]);
    }

    #[test]
    fn test_spill_frame() {
        let mut stack: SegmentedStackBeyond<u32, ()> = SegmentedStackBeyond::new();
        stack.push_frame_default();
        stack.push(1);
        stack.push_frame_default();
        stack.push(2);
        stack.push(3);

        stack.spill_frame();
        assert_eq!(stack.frame_len(), 1);
        assert_eq!(stack.as_slice(), &[1, 2, 3]);
    }

    #[test]
    fn test_detach_attach() {
        let mut stack: SegmentedStackBeyond<u32, ()> = SegmentedStackBeyond::new();
        stack.push_frame_default();
        stack.push(1);
        stack.push(2);

        let f = stack.deattach_frame().unwrap();
        assert_eq!(f.len(), 2);
        stack.attach_frame(f);
        assert_eq!(stack.as_slice(), &[1, 2]);
    }
}
