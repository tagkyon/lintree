use std::mem;
use std::ops::{Index, IndexMut};

/// A freelist allocator backed by a Vec.
///
/// Index 0 is a sentinel node that acts as the freelist head.
/// - `used` always counts the sentinel as well as user allocations.
/// - `free(0)` resets the freelist to its initial state (sentinel only).
pub trait FreeListNode {
    fn take_next_free(&mut self) -> Option<usize>;
    fn set_next_free(&mut self, pos: Option<usize>);
}

#[derive(Debug)]
pub struct FreeList<N> {
    v: Vec<N>,
    used: usize,
}
impl<N> Index<usize> for FreeList<N> {
    type Output = N;

    fn index(&self, index: usize) -> &Self::Output {
        &self.v[index]
    }
}
impl<N> IndexMut<usize> for FreeList<N> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.v[index]
    }
}
impl<N: Default> Default for FreeList<N> {
    fn default() -> Self {
        FreeList {
            v: vec![N::default()],
            used: 1,
        }
    }
}

impl<N: FreeListNode> FreeList<N> {
    pub fn new(n: N) -> Self {
        FreeList {
            v: vec![n],
            used: 1,
        }
    }
    pub fn alloc(&mut self, n: N) -> usize {
        self.used += 1;
        if let Some(to_use) = self.v[0].take_next_free() {
            let top_item = self.v[to_use].take_next_free();
            self.v[0].set_next_free(top_item);
            self.v[to_use] = n;
            to_use
        } else {
            let next = self.v.len();
            self.v.push(n);
            next
        }
    }
    pub fn free(&mut self, pos: usize) -> N
    where
        N: Default,
    {
        if pos == 0 {
            self.used = 1;
            self.v.truncate(1);
            let freed = mem::take(&mut self.v[0]);
            freed
        } else {
            self.used -= 1;
            let freed = mem::take(&mut self.v[pos]);
            let prev_free = self.v[0].take_next_free();
            self.v[pos].set_next_free(prev_free);
            self.v[0].set_next_free(Some(pos));
            freed
        }
    }
}
