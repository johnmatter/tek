use crate::*;

impl<E: Engine, W: Render<E>> LayoutMax<E> for W {}

pub trait LayoutMax<E: Engine>: Render<E> + Sized {
    fn max_x  (self, x: E::Unit) -> Max<E::Unit, Self> { Max::X(x, self) }
    fn max_y  (self, y: E::Unit) -> Max<E::Unit, Self> { Max::Y(y, self) }
    fn max_xy (self, x: E::Unit, y: E::Unit) -> Max<E::Unit, Self> { Max::XY(x, y, self) }
}

/// Enforce maximum size of drawing area
pub enum Max<U: Coordinate, T> {
    /// Enforce maximum width
    X(U, T),
    /// Enforce maximum height
    Y(U, T),
    /// Enforce maximum width and height
    XY(U, U, T),
}

impl<N: Coordinate, T> Max<N, T> {
    fn inner (&self) -> &T {
        match self { Self::X(_, i) => i, Self::Y(_, i) => i, Self::XY(_, _, i) => i, }
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Max<E:: Unit, T> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        Ok(self.inner().min_size(to)?.map(|to|match *self {
            Self::X(w, _)     => [to.w().min(w), to.h()],
            Self::Y(h, _)     => [to.w(), to.h().min(h)],
            Self::XY(w, h, _) => [to.w().min(w), to.h().min(h)],
        }.into()))
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        Ok(self.min_size(to.area().wh().into())?
            .map(|size|to.render_in(to.area().clip(size).into(), self.inner()))
            .transpose()?.unwrap_or(()))
    }
}
