#[derive(Default, Debug)]
pub struct SegmentedSlices(Vec<(usize, usize)>);

impl SegmentedSlices {
    /// Merges the top two segments into one (extends the second-to-top to cover the top)
    #[inline(always)]
    pub fn spill(&mut self) {
        let (_left_start, left_end) = self.0.pop().unwrap();
        let (right_start, _right_end) = self.0.pop().unwrap();
        self.0.push((right_start, left_end));
    }

    #[inline(always)]
    pub fn drop(&mut self) {
        self.0.pop().unwrap();
    }

    /// Extends the current segment's end by 1
    #[inline(always)]
    pub fn increase(&mut self) {
        let (start, end) = self.0.pop().unwrap();
        self.0.push((start, end + 1));
    }

    /// Pushes a new empty segment starting at the current end of the top segment (or 0 if empty)
    #[inline(always)]
    pub fn push(&mut self) {
        let next = self.0.last().map(|&(_, end)| end).unwrap_or(0);
        self.0.push((next, next));
    }

    #[inline(always)]
    pub fn last(&self) -> (usize, usize) {
        self.0.last().copied().unwrap()
    }

    /// Returns the last element of `other` within the current segment, without modifying self.
    /// The caller is responsible for calling `pop_self` afterward if the pop succeeded.
    #[inline(always)]
    pub fn pop_on<A>(&self, other: &mut Vec<A>) -> Option<A> {
        let (start, end) = self.0.last().copied().unwrap();
        if start == end {
            None
        } else {
            debug_assert!(!other.is_empty());
            other.pop()
        }
    }

    /// Shrinks the current segment's end by 1. Should be called after `pop_on` when the pop succeeded.
    #[inline(always)]
    pub fn pop_self(&mut self) {
        let (start, end) = self.0.pop().unwrap();
        debug_assert!(end > start, "pop_self called on empty segment");
        self.0.push((start, end - 1));
    }

    /// Truncates `other` to `at` elements within the current segment, without modifying self.
    /// Returns the absolute truncation index if truncation is needed, or `None` if `at >= len`.
    /// The caller is responsible for calling `truncate_self` afterward with the same `at`.
    #[inline(always)]
    pub fn truncate_on<A>(&self, other: &mut Vec<A>, at: usize) -> bool {
        if let Some(&(start, end)) = self.0.last() {
            let len = end - start;
            if at < len {
                other.truncate(start + at);
                return true;
            }
        }
        false
    }

    /// Shrinks the current segment's end to `start + at`.
    /// Should be called after `truncate_on` when truncation was needed (i.e. it returned `true`).
    #[inline(always)]
    pub fn truncate_self(&mut self, at: usize) {
        let (start, end) = self.0.pop().unwrap();
        debug_assert!(start + at <= end, "truncate_self called with at beyond segment end");
        self.0.push((start, start + at));
    }

    #[inline(always)]
    pub fn discard_on<A>(&mut self, other: &mut Vec<A>) {
        self.truncate_on(other, 0);
        self.truncate_self(0);
        self.0.pop().unwrap();
    }
}