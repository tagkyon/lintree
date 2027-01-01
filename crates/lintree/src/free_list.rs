use std::mem;
use std::ops::{Index, IndexMut};

/// What a place of a [`FreeList`] has to hold: the link to the next free place, when the
/// place is free.
pub trait FreeListNode {
    /// Takes the link to the next free place out of this place.
    fn take_next_free(&mut self) -> Option<usize>;
    /// Writes the link to the next free place in this place.
    fn set_next_free(&mut self, pos: Option<usize>);
}

/// A list in a `Vec` that uses again the places that were freed.
///
/// The place 0 is not given to anyone: it is the head of the list of free places.
/// `free(0)` empties the list.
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
    /// A list with `n` as its place 0, the head of the free places.
    pub fn new(n: N) -> Self {
        FreeList {
            v: vec![n],
            used: 1,
        }
    }
    /// Stores `n` and answers its place: a freed place when there is one, a new one at the
    /// end when there is none.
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
    /// Frees a place and answers what it held. `free(0)` frees every place.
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
