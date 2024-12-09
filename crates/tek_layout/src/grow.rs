use crate::*;

impl<E: Engine, W: Render<E>> LayoutGrow<E> for W {}

pub trait LayoutGrow<E: Engine>: Render<E> + Sized {
    fn grow_x (self, x: E::Unit) -> Grow<E::Unit, Self> {
        Grow::X(x, self)
    }
    fn grow_y (self, y: E::Unit) -> Grow<E::Unit, Self> {
        Grow::Y(y, self)
    }
    fn grow_xy (self, x: E::Unit, y: E::Unit) -> Grow<E::Unit, Self> {
        Grow::XY(x, y, self)
    }
}

/// Expand drawing area
pub enum Grow<N: Coordinate, T> {
    /// Increase width
    X(N, T),
    /// Increase height
    Y(N, T),
    /// Increase width and height
    XY(N, N, T)
}

impl<N: Coordinate, T> Grow<N, T> {
    fn inner (&self) -> &T {
        match self { Self::X(_, i) => i, Self::Y(_, i) => i, Self::XY(_, _, i) => i, }
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Grow<E::Unit, T> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        Ok(self.inner().min_size(to)?.map(|to|match *self {
            Self::X(w, _)     => [to.w() + w, to.h()],
            Self::Y(h, _)     => [to.w(), to.h() + h],
            Self::XY(w, h, _) => [to.w() + w, to.h() + h],
        }.into()))
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        Ok(self.min_size(to.area().wh().into())?
            .map(|size|to.render_in(to.area().clip(size).into(), self.inner()))
            .transpose()?.unwrap_or(()))
    }
}
