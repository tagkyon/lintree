use crate::len::FiniteLinearOrder;
use crate::{FiniteSet, Walker};
use std::marker::PhantomData;

pub struct ForwardWalker<Idx, CTX> {
    pos: usize,
    _p1: PhantomData<Idx>,
    _ctx: PhantomData<CTX>,
}

impl<Idx, CTX> Default for ForwardWalker<Idx, CTX> {
    fn default() -> Self {
        ForwardWalker {
            pos: 0,
            _p1: Default::default(),
            _ctx: Default::default(),
        }
    }
}

impl<Idx, CTX> Walker<CTX> for ForwardWalker<Idx, CTX>
where
    Idx: Sized + Copy + From<usize>,
    CTX: FiniteLinearOrder<Idx>,
{
    type Item = Idx;

    fn next(&mut self, ctx: &CTX) -> Option<Self::Item> {
        if self.pos < FiniteSet::<Idx>::len(ctx) {
            let emit_pos = self.pos;
            self.pos += 1;
            Some(emit_pos.into())
        } else {
            None
        }
    }
}

pub struct BackwarddWalker<Idx, CTX> {
    pos: Option<usize>,
    _p1: PhantomData<Idx>,
    _ctx: PhantomData<CTX>,
}
impl<Idx, CTX> BackwarddWalker<Idx, CTX> {
    pub fn new(len: usize) -> Self {
        if len == 0 {
            BackwarddWalker {
                pos: None,
                _p1: Default::default(),
                _ctx: Default::default(),
            }
        } else {
            BackwarddWalker {
                pos: Some(len - 1),
                _p1: Default::default(),
                _ctx: Default::default(),
            }
        }
    }
}

impl<Idx, CTX> Walker<CTX> for BackwarddWalker<Idx, CTX>
where
    Idx: Sized + Copy + From<usize>,
    CTX: FiniteLinearOrder<Idx>,
{
    type Item = Idx;

    fn next(&mut self, ctx: &CTX) -> Option<Self::Item> {
        if let Some(idx) = self.pos {
            if idx == 0 {
                self.pos = None;
            } else {
                self.pos = Some(idx - 1);
            }
            Some(idx.into())
        } else {
            None
        }
    }
}
