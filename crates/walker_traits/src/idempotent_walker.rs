use crate::Walker;
use std::collections::HashSet;
use std::hash::Hash;
use std::marker::PhantomData;

pub struct IdempotentWalker<CTX, T, W> {
    w: W,
    seen: HashSet<T>,
    _ctx: PhantomData<CTX>,
}

impl<CTX, T, W> IdempotentWalker<CTX, T, W> {
    pub fn new(w: W) -> Self {
        IdempotentWalker {
            w,
            seen: Default::default(),
            _ctx: Default::default(),
        }
    }
}
impl<CTX, T, W> Walker<CTX> for IdempotentWalker<CTX, T, W>
where
    W: Walker<CTX, Item = T>,
    T: Clone + Hash + Eq,
{
    type Item = T;

    fn next(&mut self, ctx: &CTX) -> Option<Self::Item> {
        while let Some(n) = self.w.next(ctx) {
            if self.seen.contains(&n) {
                continue;
            } else {
                self.seen.insert(n.clone());
                return Some(n);
            }
        }
        None
    }
}
