use crate::Walker;

pub enum WorkerRunState {
    Continue,
    Done,
}
pub trait Worker<CTX, E>: Walker<CTX, Item = Result<(), E>> {
    type CommitResult;
    fn run_n(&mut self, ctx: &CTX, steps: usize) -> Result<WorkerRunState, E> {
        for _ in 0..steps {
            if let Some(Ok(())) = self.next(ctx) {
                continue;
            } else if let Some(Err(e)) = self.next(ctx) {
                return Err(e);
            } else {
                return Ok(WorkerRunState::Done);
            }
        }
        Ok(WorkerRunState::Continue)
    }
    fn run_all(&mut self, ctx: &CTX) -> Result<(), E> {
        while let Some(r) = self.next(ctx) {
            r?;
        }
        Ok(())
    }
    fn commit(self, ctx: &mut CTX) -> Result<Self::CommitResult, E>;
    fn produce(self, ctx: &CTX) -> Result<CTX, E>
    where
        CTX: Clone,
        Self: Sized,
    {
        let mut ctx = ctx.clone().clone();
        self.commit(&mut ctx)?;
        Ok(ctx)
    }
}

pub trait WorkerNext<CTX> {
    type Error;
    type Item;
    fn next(&mut self, ctx: &CTX) -> Result<Option<Self::Item>, Self::Error>;
}
pub struct Runner<CTX, W, R> {
    w: W,
    results_queue: Vec<R>,
    _ctx: CTX,
}
pub enum RunnerControl {
    Continue,
    Done,
}
impl<CTX, W, R> Runner<CTX, W, R>
where
    W: WorkerNext<CTX, Item = R>,
{
    pub fn run_n(&mut self, ctx: &CTX, steps: usize) -> Result<RunnerControl, W::Error> {
        for _ in 0..steps {
            if let Some(r) = self.w.next(ctx)? {
                self.results_queue.push(r);
                continue;
            } else {
                return Ok(RunnerControl::Done);
            }
        }
        Ok(RunnerControl::Continue)
    }
    pub fn run_all(&mut self, ctx: &CTX) -> Result<(), W::Error> {
        while let Some(r) = self.w.next(ctx)? {
            self.results_queue.push(r);
        }
        Ok(())
    }
    pub fn consume(self) -> (W, Vec<R>) {
        (self.w, self.results_queue)
    }
}

pub enum PassControl<C, F> {
    Continue(C),
    Finish(F),
}
pub trait Pass<CTX> {
    type Event;
    type Error;
    type Continue;
    type Finish;

    fn next(
        &mut self,
        ctx: &CTX,
        event: Option<Self::Event>,
    ) -> Result<PassControl<Self::Continue, Self::Finish>, Self::Error>;
}
