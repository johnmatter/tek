use crate::*;

impl<E: Engine, R: Render<E>> LayoutBsp<E> for R {}

pub trait LayoutBsp<E: Engine>: Render<E> + Sized {
    fn when (self, cond: bool) -> If<E, Self> {
        If(Default::default(), cond, self)
    }
    fn or <B: Render<E>> (self, cond: bool, other: B) -> Either<E, Self, B> {
        Either(Default::default(), cond, self, other)
    }
    fn over <B: Render<E>> (self, other: B) -> Over<E, Self, B> {
        Over(Default::default(), self, other)
    }
    fn under <B: Render<E>> (self, other: B) -> Under<E, Self, B> {
        Under(Default::default(), self, other)
    }
    fn north_of <B: Render<E>> (self, other: B) -> North<E, Self, B> {
        North(Default::default(), self, other)
    }
    fn south_of <B: Render<E>> (self, other: B) -> South<E, Self, B> {
        South(Default::default(), self, other)
    }
    fn east_of <B: Render<E>> (self, other: B) -> East<E, Self, B> {
        East(Default::default(), self, other)
    }
    fn west_of <B: Render<E>> (self, other: B) -> West<E, Self, B> {
        West(Default::default(), self, other)
    }
}

/// Render widget if predicate is true
pub struct If<E: Engine, A: Render<E>>(PhantomData<E>, bool, A);

impl<E: Engine, A: Render<E>> Content<E> for If<E, A> {
    fn content (&self) -> impl Render<E> {
        if self.1 { Some(widget(&self.2)) } else { None }
    }
}

/// Render widget A if predicate is true, otherwise widget B
pub struct Either<E: Engine, A: Render<E>, B: Render<E>>(PhantomData<E>, bool, A, B);

pub struct Over<E: Engine, A: Render<E>, B: Render<E>>(PhantomData<E>, A, B);

pub struct Under<E: Engine, A: Render<E>, B: Render<E>>(PhantomData<E>, A, B);

pub struct North<E: Engine, A: Render<E>, B: Render<E>>(PhantomData<E>, A, B);

pub struct South<E: Engine, A: Render<E>, B: Render<E>>(PhantomData<E>, A, B);

pub struct East<E: Engine, A: Render<E>, B: Render<E>>(PhantomData<E>, A, B);

pub struct West<E: Engine, A: Render<E>, B: Render<E>>(PhantomData<E>, A, B);
