use crate::Walker;

pub enum PassControl {
    Break,
    Continue,
    Error,
}
//a pass over linear orders
pub trait SequentialPass: Sized {
    type Event;
    type Error;
    type Output;
    type ResultWalker: Walker<Self, Item = Result<Self::Output, Self::Error>>;
    fn next(&mut self, evt: &Self::Event) -> PassControl;
    fn finish(&mut self) -> Self::ResultWalker;
}

pub enum PassControlState<N> {
    Break(N),
    Continue(N),
    Error(N),
}
/*
pub struct Parallel<L, R> {
    left: PassControlState<L>,
    right: PassControlState<R>,
}

implementation<
        Event,
        Error,
        Output,
        L: SequentialPass<Event = Event, Error = Error, Output = Output>,
        R: SequentialPass<Event = Event, Error = Error, Output = Output>,
    > SequentialPass for Parallel<L, R>
{
    type Event = Event;
    type Error = Error;
    type Output = Output;
    type ResultWalker = ();

    fn next(&mut self, evt: &Self::Event) -> PassControl {
        match &mut self.left {
            PassControlState::Break(_) | PassControlState::Error(_) => {
                //do nothing
            }
            PassControlState::Continue(l) => match l.next(evt) {
                PassControl::Break => {
                    self.left = PassControlState::Break(l);
                }
                PassControl::Continue => {
                    self.left = PassControlState::Continue(l);
                }
                PassControl::Error => {
                    self.left = PassControlState::Error(l);
                }
            },
        }
        match &mut self.right {
            PassControlState::Break(_) | PassControlState::Error(_) => {
                //do nothing
            }
            PassControlState::Continue(r) => match r.next(evt) {
                PassControl::Break => {
                    self.right = PassControlState::Break(r);
                }
                PassControl::Continue => {
                    self.right = PassControlState::Continue(r);
                }
                PassControl::Error => {
                    self.right = PassControlState::Error(r);
                }
            },
        }
        PassControl::Continue
    }

    fn finish(&mut self) -> Self::ResultWalker {
        todo!()
    }
}*/
