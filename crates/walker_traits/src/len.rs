use crate::linear_order::{BackwarddWalker, ForwardWalker};
use crate::MapContext;
use std::ops::Index;

pub trait FiniteSet<Idx>
where
    Idx: Sized + Copy + From<usize>,
{
    fn is_empty(&self) -> bool {
        FiniteSet::<Idx>::len(self) == 0
    }
    fn len(&self) -> usize;
}

impl<T: Clone> FiniteSet<usize> for Vec<T> {
    fn is_empty(&self) -> bool {
        Vec::is_empty(self)
    }
    fn len(&self) -> usize {
        Vec::len(self)
    }
}

impl<Idx, W, F> FiniteSet<Idx> for MapContext<W, F>
where
    W: FiniteSet<Idx>,
    Idx: Sized + Copy + From<usize>,
{
    fn len(&self) -> usize {
        self.walker.len()
    }
    fn is_empty(&self) -> bool {
        self.walker.is_empty()
    }
}

impl<Idx, W, F> Index<Idx> for MapContext<W, F>
where
    W: Index<Idx>,
{
    type Output = W::Output;

    fn index(&self, index: Idx) -> &Self::Output {
        self.walker.index(index)
    }
}

pub trait FiniteLinearOrder<Idx>: FiniteSet<Idx> + Index<Idx>
where
    Idx: Sized + Copy + From<usize>,
{
    fn last(&self) -> Option<&Self::Output>
    where
        Self::Output: Sized,
    {
        if FiniteSet::<Idx>::is_empty(self) {
            None
        } else {
            let idx: Idx = (FiniteSet::<Idx>::len(self) - 1).into();
            Some(Index::index(self, idx))
        }
    }
    fn first(&self) -> Option<&Self::Output>
    where
        Self::Output: Sized,
    {
        if FiniteSet::<Idx>::is_empty(self) {
            None
        } else {
            let idx: Idx = (0).into();
            Some(Index::index(self, idx))
        }
    }
    fn walk_forward(&self) -> ForwardWalker<Idx, Self>
    where
        Self: Sized,
    {
        ForwardWalker::default()
    }
    fn walk_backward(&self) -> BackwarddWalker<Idx, Self>
    where
        Self: Sized,
    {
        BackwarddWalker::new(self.len())
    }
}

impl<Idx, T> FiniteLinearOrder<Idx> for T
where
    Idx: Sized + Copy + From<usize>,
    T: FiniteSet<Idx> + Index<Idx>,
{
}
