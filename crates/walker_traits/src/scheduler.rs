pub struct MapContextScheduler<S, F> {
    f: F,
    scheduler: S,
}

impl<CTX1, CTX2, S: Scheduler<CTX1>, F> Scheduler<CTX2> for MapContextScheduler<S, F>
where
    F: FnMut(&CTX2) -> &CTX1,
{
    type WorkId = S::WorkId;
    type Result = S::Result;
    type InputIterator<'a>  = S::InputIterator<'a> where Self: 'a, Self::Result: 'a;

    fn next_work(&mut self, ctx: &CTX2, r: Self::Result) -> Option<Self::WorkId> {
        self.scheduler.next_work((self.f)(ctx), r)
    }

    fn get_inputs_iter(&self) -> Self::InputIterator<'_> {
        self.scheduler.get_inputs_iter()
    }
}
pub trait Scheduler<CTX> {
    type WorkId;
    type Result;
    type InputIterator<'a>: Iterator<Item = (Self::WorkId, &'a Self::Result)>
    where
        Self: 'a,
        Self::Result: 'a;
    fn next_work(&mut self, g: &CTX, r: Self::Result) -> Option<Self::WorkId>;
    fn get_inputs_iter<'a>(&'a self) -> Self::InputIterator<'a>;
    fn map_context<CTX2, F>(self, f: F) -> MapContextScheduler<Self, F>
    where
        Self: Sized,
        F: FnMut(&CTX2) -> &CTX,
    {
        MapContextScheduler { f, scheduler: self }
    }
}
