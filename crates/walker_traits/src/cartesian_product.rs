use crate::Walker;
use std::marker::PhantomData;

pub struct CartesianProductWalker<W1, W2, GF, CTX, A>
where
    W1: Walker<CTX>,
    W2: Walker<CTX>,
{
    left_w: W1,
    right_w: W2,
    gen_fn: GF,
    right_argument: A,
    last_left_item: Option<W1::Item>,
    _ctx: PhantomData<CTX>,
}

impl<W1, W2, GF, CTX, A> CartesianProductWalker<W1, W2, GF, CTX, A>
where
    W1: Walker<CTX>,
    W2: Walker<CTX>,
    W1::Item: Clone,
    GF: Fn(&CTX, &A) -> W2,
{
    pub fn new(left_w: W1, right_generator: GF, right_argument: A, ctx: &CTX) -> Self {
        CartesianProductWalker {
            left_w,
            right_w: (right_generator)(ctx, &right_argument),
            gen_fn: right_generator,
            right_argument,
            last_left_item: None,
            _ctx: Default::default(),
        }
    }
}

impl<W1, W2, GF, CTX, A> Walker<CTX> for CartesianProductWalker<W1, W2, GF, CTX, A>
where
    W1: Walker<CTX>,
    W2: Walker<CTX>,
    GF: Fn(&CTX, &A) -> W2,
    W1::Item: Clone,
{
    type Item = (W1::Item, W2::Item);

    fn next(&mut self, context: &CTX) -> Option<Self::Item> {
        if let Some(left) = self.last_left_item.clone() {
            if let Some(right) = self.right_w.next(context) {
                Some((left, right))
            } else if let Some(new_left) = self.left_w.next(context) {
                self.last_left_item = Some(new_left.clone());
                self.right_w = (self.gen_fn)(context, &self.right_argument);
                self.right_w
                    .next(context)
                    .map(|new_right| (new_left, new_right))
            } else {
                //not more items
                self.last_left_item = None;
                None
            }
        } else if let Some(new_left) = self.left_w.next(context) {
            self.last_left_item = Some(new_left.clone());
            self.right_w = (self.gen_fn)(context, &self.right_argument);
            self.right_w
                .next(context)
                .map(|new_right| (new_left, new_right))
        } else {
            //not more items
            self.last_left_item = None;
            None
        }
    }
}
