extern crate core;

pub mod branch_walker;
pub mod cartesian_product;
pub mod debugger;
mod dfs_event;
mod ennumerate;
mod idempotent_walker;
mod len;
mod linear_order;
pub mod parser;
pub mod pass;
pub mod scheduler;
pub mod worker;
pub mod zipper_walker;

pub use dfs_event::DfsEvent;
pub use len::{FiniteLinearOrder, FiniteSet};
pub use parser::{EventParser, ParseImmediate, ParserControl};
//use std::iter::Filter;
use crate::cartesian_product::CartesianProductWalker;
use crate::ennumerate::EnumerateWalker;
use crate::idempotent_walker::IdempotentWalker;
use either::Either;
use std::marker::PhantomData;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ParentId(pub usize);

impl From<usize> for ParentId {
    fn from(value: usize) -> Self {
        ParentId(value)
    }
}
impl From<ParentId> for usize {
    fn from(value: ParentId) -> Self {
        value.0
    }
}
pub struct WalkerMap<W, I, O, C1, C2> {
    w: W,
    tr: fn(I) -> O,
    unwrap: fn(&C1) -> &C2,
}

impl<W, I, O, C1, C2> WalkerMap<W, I, O, C1, C2> {
    pub fn new(w: W, tr: fn(I) -> O, unwrap: fn(&C1) -> &C2) -> Self {
        WalkerMap { w, tr, unwrap }
    }
}

impl<CTX, W: Walker<C2, Item = I>, C2, I, O> Walker<CTX> for WalkerMap<W, I, O, CTX, C2> {
    type Item = O;
    fn next(&mut self, ctx: &CTX) -> Option<Self::Item> {
        if let Some(i) = self.w.next((self.unwrap)(ctx)) {
            Some((self.tr)(i))
        } else {
            None
        }
    }
}

pub trait PristineWalker<CTX> {
    type Item;
    fn next(&mut self, ctx: CTX) -> Option<Self::Item>;
}

pub struct Filter<CTX, W, P> {
    _ctx: PhantomData<CTX>,
    walker: W,
    predicate: P,
}

impl<CTX, W, P> Filter<CTX, W, P> {
    pub fn new(walker: W, predicate: P) -> Self {
        Filter {
            walker,
            predicate,
            _ctx: PhantomData::default(),
        }
    }
}
pub struct FilterMap<CTX, W, F> {
    _ctx: PhantomData<CTX>,
    walker: W,
    f: F,
}

impl<CTX, W, F> FilterMap<CTX, W, F> {
    pub fn new(walker: W, f: F) -> Self {
        FilterMap {
            walker,
            f,
            _ctx: PhantomData::default(),
        }
    }
}
impl<CTX, B, W, F> Walker<CTX> for FilterMap<CTX, W, F>
where
    W: Walker<CTX>,
    F: FnMut(&CTX, W::Item) -> Option<B>,
{
    type Item = B;

    fn next(&mut self, ctx: &CTX) -> Option<Self::Item> {
        while let Some(item) = self.walker.next(ctx) {
            if let Some(item) = (self.f)(ctx, item) {
                return Some(item);
            } else {
                continue;
            }
        }
        return None;
    }
}

pub struct Map<CTX, W, F> {
    _ctx: PhantomData<CTX>,
    walker: W,
    f: F,
}

impl<CTX, W, F> Map<CTX, W, F> {
    pub fn new(walker: W, f: F) -> Self {
        Map {
            walker,
            f,
            _ctx: PhantomData::default(),
        }
    }
}
impl<CTX, B, W, F> Walker<CTX> for Map<CTX, W, F>
where
    W: Walker<CTX>,
    F: FnMut(&CTX, W::Item) -> B,
{
    type Item = B;

    fn next(&mut self, ctx: &CTX) -> Option<Self::Item> {
        if let Some(item) = self.walker.next(ctx) {
            return Some((self.f)(ctx, item));
        }
        return None;
    }
}
pub struct MapContext<W, F> {
    f: F,
    walker: W,
}

impl<CTX1, CTX2, W: Walker<CTX1>, F> Walker<CTX2> for MapContext<W, F>
where
    F: FnMut(&CTX2) -> &CTX1,
{
    type Item = W::Item;

    fn next(&mut self, ctx: &CTX2) -> Option<Self::Item> {
        self.walker.next((self.f)(ctx))
    }
}

impl<CTX, W, P> Walker<CTX> for Filter<CTX, W, P>
where
    W: Walker<CTX>,
    P: FnMut(&CTX, &W::Item) -> bool,
{
    type Item = W::Item;

    fn next(&mut self, ctx: &CTX) -> Option<Self::Item> {
        while let Some(item) = self.walker.next(ctx) {
            if (self.predicate)(ctx, &item) {
                return Some(item);
            } else {
                continue;
            }
        }
        return None;
    }
}
pub trait Walker<CTX> {
    type Item;
    fn next(&mut self, ctx: &CTX) -> Option<Self::Item>;
    fn idempotent(self) -> IdempotentWalker<CTX, Self::Item, Self>
    where
        Self: Sized,
    {
        IdempotentWalker::new(self)
    }
    fn filter<P>(self, predicate: P) -> Filter<CTX, Self, P>
    where
        Self: Sized,
        P: FnMut(&CTX, &Self::Item) -> bool,
    {
        Filter::new(self, predicate)
    }
    fn filter_map<B, F>(self, f: F) -> FilterMap<CTX, Self, F>
    where
        Self: Sized,
        F: FnMut(&CTX, Self::Item) -> Option<B>,
    {
        FilterMap::new(self, f)
    }
    fn map<B, F>(self, f: F) -> Map<CTX, Self, F>
    where
        Self: Sized,
        F: FnMut(&CTX, Self::Item) -> B,
    {
        Map::new(self, f)
    }
    fn chain<W>(self, w: W) -> ChainWalker<Self, W, CTX>
    where
        Self: Sized,
        W: Walker<CTX, Item = Self::Item>,
    {
        ChainWalker::new(self, w)
    }
    fn prepend_unit(self, item: Self::Item) -> ChainWalker<UnitWalker<Self::Item>, Self, CTX>
    where
        Self: Sized,
    {
        UnitWalker::new(item).chain(self)
    }
    fn append_unit(self, item: Self::Item) -> ChainWalker<Self, UnitWalker<Self::Item>, CTX>
    where
        Self: Sized,
    {
        self.chain(UnitWalker::new(item))
    }
    fn advance_until<F>(&mut self, ctx: &CTX, p: F) -> Option<Self::Item>
    where
        Self: Sized,
        F: FnMut(&CTX, &Self::Item) -> bool,
    {
        let mut filter = Filter::new(self, p);
        filter.next(ctx)
    }
    fn unfold_iter<F, I>(self, f: F) -> UnfoldIter<Self, F, I::IntoIter, I, I::Item>
    where
        Self: Sized,
        I: IntoIterator,
        F: FnMut(&CTX, Self::Item) -> I,
    {
        UnfoldIter::new(self, f)
    }
    fn map_context<CTX2, F>(self, f: F) -> MapContext<Self, F>
    where
        Self: Sized,
        F: FnMut(&CTX2) -> &CTX,
    {
        MapContext { f, walker: self }
    }
    fn into_iter(self, ctx: &CTX) -> Iter<CTX, Self>
    where
        Self: Sized,
    {
        Iter { w: self, ctx }
    }
    fn make_iter(self, ctx: &CTX) -> Iter<CTX, Self>
    where
        Self: Sized,
    {
        Iter { w: self, ctx }
    }
    fn enumerate(self) -> EnumerateWalker<CTX, Self>
    where
        Self: Sized,
    {
        EnumerateWalker {
            w: self,
            pos: 0,
            _ctx: Default::default(),
        }
    }
    //iterate over walker with a find function and return the first item that match
    fn find_first<V, F: Fn(Self::Item) -> Option<V>>(mut self, ctx: &CTX, match_fn: F) -> Option<V>
    where
        Self: Sized,
    {
        while let Some(i) = self.next(ctx) {
            if let Some(v) = match_fn(i) {
                return Some(v);
            } else {
                continue;
            }
        }
        None
    }
    //crete the catesian poduct between two walkers
    fn product<W2, GF, A>(
        self,
        walker_factory: GF,
        argument: A,
        ctx: &CTX,
    ) -> CartesianProductWalker<Self, W2, GF, CTX, A>
    where
        Self: Sized,
        W2: Walker<CTX>,
        Self::Item: Clone,
        GF: Fn(&CTX, &A) -> W2,
    {
        CartesianProductWalker::new(self, walker_factory, argument, ctx)
    }
}

pub struct WalkerBuilder;

impl WalkerBuilder {
    pub fn unit<T>(t: T) -> UnitWalker<T> {
        UnitWalker::new(t)
    }
    pub fn from_iter<CTX, I, Into>(ctx: &CTX, t: Into) -> IterWalker<CTX, I>
    where
        Into: IntoIterator<IntoIter = I>,
    {
        IterWalker {
            i: t.into_iter(),
            _p: Default::default(),
        }
    }
}
pub trait WalkerReverse<CTX>: Walker<CTX> {
    type Reverse: Walker<CTX, Item = Self::Item>;
    //reverse the current walker
    fn reverse(self, ctx: &CTX) -> Self::Reverse;
}
pub trait StreamWalker<CTX>: Sized {
    type Item<'a>
    where
        CTX: 'a;
    fn next<'a>(&mut self, ctx: &'a CTX) -> Option<Self::Item<'a>>;
    fn into_iter(self, ctx: &CTX) -> StreamIter<CTX, Self> {
        StreamIter { w: self, ctx }
    }
}
pub struct Iter<'a, CTX, W> {
    w: W,
    ctx: &'a CTX,
}

impl<'a, CTX, W: Walker<CTX>> Iterator for Iter<'a, CTX, W> {
    type Item = W::Item;

    fn next(&mut self) -> Option<Self::Item> {
        self.w.next(self.ctx)
    }
}
pub struct StreamIter<'a, CTX, W> {
    w: W,
    ctx: &'a CTX,
}

impl<'a, CTX, W: StreamWalker<CTX>> Iterator for StreamIter<'a, CTX, W> {
    type Item = W::Item<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        self.w.next(self.ctx)
    }
}
pub trait SpaceWalker<Space, Context> {
    type Item;
    fn next(&mut self, space: &Space, ctx: &mut Context) -> Option<Self::Item>;
}
pub trait GetCursor {
    type Cursor;
    fn get_cursor(&self) -> Option<Self::Cursor>;
}
pub trait WalkerRef<CTX> {
    type Item;
    fn next(&mut self, ctx: &CTX) -> Option<&Self::Item>;
}

//can modify the ctx while it walks over it
pub trait MutWalker<CTX> {
    type Item;
    fn next(&mut self, ctx: &mut CTX) -> Option<Self::Item>;
}

impl<T, W: Walker<T>> Walker<T> for Option<W> {
    type Item = W::Item;
    fn next(&mut self, ctx: &T) -> Option<Self::Item> {
        if let Some(w) = self {
            w.next(ctx)
        } else {
            None
        }
    }
}

#[derive(Copy, Clone)]
pub enum UnfoldIterState {
    NextWalkerItem,
    NextIterItem,
    Finished,
}
pub struct UnfoldIter<W, F, Iter, IntoIter, T> {
    f: F,
    walker: W,
    iter: Option<Iter>,
    state: UnfoldIterState,
    _item: PhantomData<T>,
    _into_iter: PhantomData<IntoIter>,
}

impl<W, F, Iter, IntoIter, T> UnfoldIter<W, F, Iter, IntoIter, T> {
    pub fn new(w: W, f: F) -> Self {
        UnfoldIter {
            f,
            walker: w,
            iter: None,
            state: UnfoldIterState::NextWalkerItem,
            _item: Default::default(),
            _into_iter: Default::default(),
        }
    }
}
impl<CTX, W, F, IntoIter, T> Walker<CTX> for UnfoldIter<W, F, IntoIter::IntoIter, IntoIter, T>
where
    W: Walker<CTX>,
    F: FnMut(&CTX, W::Item) -> IntoIter,
    IntoIter: IntoIterator<Item = T>,
{
    type Item = T;
    fn next(&mut self, ctx: &CTX) -> Option<Self::Item> {
        loop {
            match self.state {
                UnfoldIterState::NextWalkerItem => {
                    if let Some(next_w) = self.walker.next(ctx) {
                        self.iter = Some((self.f)(ctx, next_w).into_iter());
                        self.state = UnfoldIterState::NextIterItem;
                        continue;
                    } else {
                        self.state = UnfoldIterState::Finished;
                        return None;
                    }
                }
                UnfoldIterState::NextIterItem => {
                    if let Some(mut iter) = self.iter.take() {
                        if let Some(next) = iter.next() {
                            self.iter = Some(iter);
                            self.state = UnfoldIterState::NextIterItem;
                            return Some(next);
                        }
                    }
                    self.state = UnfoldIterState::NextWalkerItem;
                    continue;
                }
                UnfoldIterState::Finished => return None,
            }
        }
    }
}

impl<T, CTX> Walker<CTX> for &mut T
where
    T: Walker<CTX>,
{
    type Item = T::Item;

    fn next(&mut self, ctx: &CTX) -> Option<Self::Item> {
        (**self).next(ctx)
    }
}
pub trait IndexedWalker<CTX>: Walker<CTX> {
    type Index: Sized;
    fn current_index(&self) -> Option<Self::Index>;
}
pub trait ScopeWalker<CTX>: Walker<CTX> {
    type Key: Sized;
    type Value;
    fn get_value(&self, k: &Self::Key) -> Option<Self::Value>;
}

pub struct UnitWalker<T>(Option<T>);

impl<T> UnitWalker<T> {
    pub fn new(t: T) -> Self {
        UnitWalker(Some(t))
    }
}
impl<CTX, T> Walker<CTX> for UnitWalker<T> {
    type Item = T;

    fn next(&mut self, ctx: &CTX) -> Option<Self::Item> {
        self.0.take()
    }
}

pub struct ChainWalker<W1, W2, CTX>(W1, W2, PhantomData<CTX>);

impl<W1, W2, CTX> ChainWalker<W1, W2, CTX> {
    pub fn new(w1: W1, w2: W2) -> Self {
        ChainWalker(w1, w2, PhantomData::default())
    }
}

impl<W1, W2, CTX> Walker<CTX> for ChainWalker<W1, W2, CTX>
where
    W1: Walker<CTX>,
    W2: Walker<CTX, Item = W1::Item>,
{
    type Item = W1::Item;

    fn next(&mut self, ctx: &CTX) -> Option<Self::Item> {
        if let Some(n) = self.0.next(ctx) {
            Some(n)
        } else {
            self.1.next(ctx)
        }
    }
}

pub struct IterWalker<CTX, I> {
    i: I,
    _p: PhantomData<CTX>,
}

impl<CTX, I> Walker<CTX> for IterWalker<CTX, I>
where
    I: Iterator,
{
    type Item = I::Item;

    fn next(&mut self, ctx: &CTX) -> Option<Self::Item> {
        self.i.next()
    }
}

impl<CTX, L, R> Walker<CTX> for Either<L, R>
where
    L: Walker<CTX>,
    R: Walker<CTX, Item = L::Item>,
{
    type Item = L::Item;

    fn next(&mut self, ctx: &CTX) -> Option<Self::Item> {
        match self {
            Either::Left(l) => l.next(ctx),
            Either::Right(r) => r.next(ctx),
        }
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        assert_eq!(2 + 2, 4);
    }
}
