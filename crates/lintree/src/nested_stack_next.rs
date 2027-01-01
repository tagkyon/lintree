#[derive(Debug)]
pub struct Frame<D> {
    len: usize,
    pub data: D,
}

#[derive(Debug)]
pub struct SegmentedStack<T, D> {
    pub items: Vec<T>,
    pub frames: Vec<Frame<D>>,
}

impl<'a, T, D> IntoIterator for &'a SegmentedStack<T, D> {
    type Item = &'a T;
    type IntoIter = core::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        if let Some(f) = self.frames.last() {
            let start = self.items.len() - f.len;
            self.items[start..self.items.len()].iter()
        } else {
            core::slice::Iter::default()
        }
    }
}
impl<T, D> Default for SegmentedStack<T, D> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T, D> SegmentedStack<T, D> {
    // Create a new NestedStack
    pub fn new() -> Self {
        SegmentedStack {
            items: Default::default(),
            frames: Default::default(),
        }
    }
    pub fn with_capacity(base_stack: usize, frame_stack: usize) -> Self {
        SegmentedStack {
            items: Vec::with_capacity(base_stack),
            frames: Vec::with_capacity(frame_stack),
        }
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
        self.frames.last_mut().unwrap().len += 1;
    }
    #[inline(always)]
    // Push an element onto the stack
    pub fn truncate_nested(&mut self) {
        self.items.truncate(0);
        self.frames.truncate(0);
    }

    #[inline(always)]
    // Pop an element from the stack
    pub fn pop(&mut self) -> Option<T> {
        let frame = self.frames.last_mut().unwrap();
        if frame.len > 0 {
            frame.len -= 1;
            self.items.pop()
        } else {
            None
        }
    }
    pub fn as_slice(&self) -> &[T] {
        let len = self.frames.last().unwrap().len;
        let start = self.items.len() - len;
        let end = self.items.len();
        &self.items[start..end]
    }
    pub fn as_slice_mut(&mut self) -> &mut [T] {
        let len = self.frames.last().unwrap().len;
        let start = self.items.len() - len;
        let end = self.items.len();
        &mut self.items[start..end]
    }
    pub fn frame_iterator_reverse(&self) -> impl Iterator<Item = &D> {
        self.frames.iter().rev().map(|frame| &frame.data)
    }
    #[inline(always)]
    // Create a new frame
    pub fn push_frame(&mut self, data: D) {
        self.frames.push(Frame { len: 0, data });
    }
    #[inline(always)]
    pub fn push_frame_with_args(&mut self, data: D, arity: usize) {
        self.frames.last_mut().unwrap().len -= arity;
        self.frames.push(Frame { len: arity, data });
    }

    #[inline(always)]
    pub fn push_frame_default(&mut self)
    where
        D: Default,
    {
        self.frames.push(Frame {
            len: 0,
            data: D::default(),
        });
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
    // Remove the current frame
    pub fn deattach_frame(&mut self) -> Option<Frame<D>> {
        self.frames.pop()
    }
    #[inline(always)]
    // Remove the current frame
    pub fn attach_frame(&mut self, f: Frame<D>) {
        self.frames.push(f);
    }
    pub fn spill_frame(&mut self) {
        let last = self.frames.pop().unwrap();
        let mut next = self.frames.pop().unwrap();
        next.len = next.len + last.len;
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
    /// In a segmented stack architecture, each frame maintains its own item count.
    /// This function transfers ownership of `n` items from the frame immediately
    /// below the current frame to the current frame, effectively "pulling up"
    /// values so they become accessible to the currently executing function.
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
    /// - The current frame (last) must have capacity to accommodate `n` more items
    ///   (capacity is managed separately, often with overflow checking)
    ///
    /// # Postconditions
    ///
    /// - Previous frame's item count decreases by `n`
    /// - Current frame's item count increases by `n`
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
    /// // Before: Frame 0 has 5 items, Frame 1 (current) has 2 items
    /// stack.pull(3);
    /// // After: Frame 0 has 2 items, Frame 1 has 5 items
    /// ```
    pub fn pull(&mut self, n: usize) {
        let frame_len = self.frames.len();
        debug_assert!(frame_len >= 2);
        debug_assert!(self.frames[frame_len - 2].len >= n);
        self.frames[frame_len - 2].len -= n;
        self.frames[frame_len - 1].len += n;
    }
    pub fn is_frame_stack_empty(&self) -> bool {
        self.frames.is_empty()
    }
    // Get the total number of elements in the stack
    pub fn nested_len(&self) -> usize {
        self.items.len()
    }
    // Get the total number of elements in the stack
    pub fn is_nested_empty(&self) -> bool {
        self.items.is_empty()
    }
    // Check if the stack is empty
    pub fn is_empty(&self) -> bool {
        self.frames.last().map(|f| f.len == 0).unwrap_or(true)
    }
    //get the current frame len
    pub fn len(&self) -> usize {
        self.frames.last().map(|x| x.len).unwrap_or_default()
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
            if at < current_frame.len {
                self.items
                    .truncate(self.items.len() - current_frame.len + at);
                current_frame.len = at
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_nested_stack() {
        let stack: SegmentedStack<i32, String> = SegmentedStack::new();
        assert!(stack.is_nested_empty());
        assert!(stack.is_empty());
    }

    #[test]
    fn test_push_pop() {
        let mut stack: SegmentedStack<u32, ()> = SegmentedStack::new();
        stack.push_frame_default();
        stack.push(1);
        stack.push(2);
        assert_eq!(stack.pop(), Some(2));
        assert_eq!(stack.pop(), Some(1));
        assert_eq!(stack.pop(), None);
    }

    #[test]
    fn test_frames() {
        let mut stack = SegmentedStack::new();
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
        let mut stack = SegmentedStack::<i32, String>::new();
        assert!(stack.is_empty());
        assert!(stack.is_nested_empty());

        stack.push_frame("New Frame".to_string());
        assert!(stack.is_empty());
        assert!(stack.is_nested_empty());
    }
}
