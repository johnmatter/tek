use crate::*;

impl<E: Engine, W: Render<E>> LayoutMin<E> for W {}

pub trait LayoutMin<E: Engine>: Render<E> + Sized {
    fn min_x  (self, x: E::Unit) -> Min<E::Unit, Self> { Min::X(x, self) }
    fn min_y  (self, y: E::Unit) -> Min<E::Unit, Self> { Min::Y(y, self) }
    fn min_xy (self, x: E::Unit, y: E::Unit) -> Min<E::Unit, Self> { Min::XY(x, y, self) }
}

/// Enforce minimum size of drawing area
pub enum Min<U: Coordinate, T> {
    /// Enforce minimum width
    X(U, T),
    /// Enforce minimum height
    Y(U, T),
    /// Enforce minimum width and height
    XY(U, U, T),
}
impl<N: Coordinate, T> Min<N, T> {
    pub fn inner (&self) -> &T {
        match self { Self::X(_, i) => i, Self::Y(_, i) => i, Self::XY(_, _, i) => i, }
    }
}
impl<E: Engine, T: Render<E>> Render<E> for Min<E::Unit, T> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        Ok(self.inner().min_size(to)?.map(|to|match *self {
            Self::X(w, _)     => [to.w().max(w), to.h()],
            Self::Y(h, _)     => [to.w(), to.h().max(h)],
            Self::XY(w, h, _) => [to.w().max(w), to.h().max(h)],
        }.into()))
    }
    // TODO: 🡘  🡙 ←🡙→
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        Ok(self.min_size(to.area().wh().into())?
            .map(|size|to.render_in(to.area().clip(size).into(), self.inner()))
            .transpose()?.unwrap_or(()))
    }
}
