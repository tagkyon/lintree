use crate::Walker;
use std::marker::PhantomData;

pub struct EnumerateWalker<CTX, W> {
    pub(crate) w: W,
    pub(crate) pos: usize,
    pub(crate) _ctx: PhantomData<CTX>,
}

impl<CTX, W> Walker<CTX> for EnumerateWalker<CTX, W>
where
    W: Walker<CTX>,
{
    type Item = (usize, W::Item);

    fn next(&mut self, ctx: &CTX) -> Option<Self::Item> {
        if let Some(i) = self.w.next(ctx) {
            let emit = (self.pos, i);
            self.pos += 1;
            Some(emit)
        } else {
            None
        }
    }
}
