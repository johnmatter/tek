use crate::*;

pub trait LayoutSplit<E: Engine>: Render<E> + Sized {
    fn split <W: Render<E>> (
        self, direction: Direction, amount: E::Unit, other: W
    ) -> Split<E, Self, W> { Split::new(direction, amount, self, other) }
    fn split_flip <W: Render<E>> (
        self, direction: Direction, amount: E::Unit, other: W
    ) -> Split<E, W, Self> { Split::new(direction, amount, other, self) }
}

/// A binary split with fixed proportion
pub struct Split<E: Engine, A: Render<E>, B: Render<E>>(
    pub Direction, pub E::Unit, A, B, PhantomData<E>
);

impl<E: Engine, A: Render<E>, B: Render<E>> Split<E, A, B> {
    pub fn new (direction: Direction, proportion: E::Unit, a: A, b: B) -> Self {
        Self(direction, proportion, a, b, Default::default())
    }
    pub fn up (proportion: E::Unit, a: A, b: B) -> Self {
        Self(Direction::Up, proportion, a, b, Default::default())
    }
    pub fn down (proportion: E::Unit, a: A, b: B) -> Self {
        Self(Direction::Down, proportion, a, b, Default::default())
    }
    pub fn left (proportion: E::Unit, a: A, b: B) -> Self {
        Self(Direction::Left, proportion, a, b, Default::default())
    }
    pub fn right (proportion: E::Unit, a: A, b: B) -> Self {
        Self(Direction::Right, proportion, a, b, Default::default())
    }
}

impl<E: Engine, A: Render<E>, B: Render<E>> Render<E> for Split<E, A, B> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        Ok(Some(to))
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        let (a, b) = to.area().split_fixed(self.0, self.1);
        to.render_in(a.into(), &self.2)?;
        to.render_in(b.into(), &self.3)?;
        Ok(())
    }
}
