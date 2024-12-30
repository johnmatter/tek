use crate::*;
use super::*;

impl<E: Engine, A: Render<E>> Render<E> for When<E, A> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        let Self(cond, item, ..) = self;
        if *cond { item.min_size(to) } else { Ok(Some([0.into(), 0.into()].into())) }
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        let Self(cond, item, ..) = self;
        if *cond { item.render(to) } else { Ok(()) }
    }
}

impl<E: Engine, A: Render<E>, B: Render<E>> Render<E> for Either<E, A, B> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        let Self(cond, item, other, ..) = self;
        if *cond { item.min_size(to) } else { other.min_size(to) }
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        let Self(cond, item, other, ..) = self;
        if *cond { item.render(to) } else { other.render(to) }
    }
}
