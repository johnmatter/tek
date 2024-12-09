use crate::*;

impl<E: Engine> LayoutMinMax<E> for E {}

pub trait LayoutMinMax<E: Engine> {
    fn min_x <W: Render<E>> (x: E::Unit, w: W) -> Min<E::Unit, W> {
        Min::X(x, w)
    }
    fn min_y <W: Render<E>> (y: E::Unit, w: W) -> Min<E::Unit, W> {
        Min::Y(y, w) 
    }
    fn min_xy <W: Render<E>> (x: E::Unit, y: E::Unit, w: W) -> Min<E::Unit, W> {
        Min::XY(x, y, w)
    }
    fn max_x <W: Render<E>> (x: E::Unit, w: W) -> Max<E::Unit, W> {
        Max::X(x, w)
    }
    fn max_y <W: Render<E>> (y: E::Unit, w: W) -> Max<E::Unit, W> {
        Max::Y(y, w)
    }
    fn max_xy <W: Render<E>> (x: E::Unit, y: E::Unit, w: W) -> Max<E::Unit, W> {
        Max::XY(x, y, w)
    }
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
