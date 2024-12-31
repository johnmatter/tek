use crate::*;

/// A binary split with fixed proportion
pub struct Split<E, A, B>(pub bool, pub Direction, pub E::Unit, A, B, PhantomData<E>)
where E: Engine, A: Content<E>, B: Content<E>;

impl<E: Engine, A: Content<E>, B: Content<E>> Split<E, A, B> {
    #[inline] pub fn new (flip: bool, direction: Direction, proportion: E::Unit, a: A, b: B) -> Self {
        Self(flip, direction, proportion, a, b, Default::default())
    }
    #[inline] pub fn n (flip: bool, proportion: E::Unit, a: A, b: B) -> Self {
        Self::new(flip, North, proportion, a, b)
    }
    #[inline] pub fn s (flip: bool, proportion: E::Unit, a: A, b: B) -> Self {
        Self::new(flip, South, proportion, a, b)
    }
    #[inline] pub fn e (flip: bool, proportion: E::Unit, a: A, b: B) -> Self {
        Self::new(flip, West, proportion, a, b)
    }
    #[inline] pub fn w (flip: bool, proportion: E::Unit, a: A, b: B) -> Self {
        Self::new(flip, East, proportion, a, b)
    }
}

impl<E: Engine, A: Content<E>, B: Content<E>> Content<E> for Split<E, A, B> {
    fn render (&self, to: &mut E::Output) {
        let (a, b) = self.1.split_fixed(to.area(), self.2);
        if self.0 {
            to.place(a.into(), &self.4);
            to.place(b.into(), &self.3);
        } else {
            to.place(a.into(), &self.3);
            to.place(b.into(), &self.4);
        }
    }
}
