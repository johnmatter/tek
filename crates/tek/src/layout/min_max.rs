use crate::*;

impl<E: Engine> LayoutMinMax<E> for E {}

pub trait LayoutMinMax<E: Engine> {
    fn min_x <W: Render<E>> (x: E::Unit, w: W) -> Min<E, W> {
        Min::X(x, w)
    }
    fn min_y <W: Render<E>> (y: E::Unit, w: W) -> Min<E, W> {
        Min::Y(y, w) 
    }
    fn min_xy <W: Render<E>> (x: E::Unit, y: E::Unit, w: W) -> Min<E, W> {
        Min::XY(x, y, w)
    }
    fn max_x <W: Render<E>> (x: E::Unit, w: W) -> Max<E, W> {
        Max::X(x, w)
    }
    fn max_y <W: Render<E>> (y: E::Unit, w: W) -> Max<E, W> {
        Max::Y(y, w)
    }
    fn max_xy <W: Render<E>> (x: E::Unit, y: E::Unit, w: W) -> Max<E, W> {
        Max::XY(x, y, w)
    }
}

/// Enforce minimum size of drawing area
pub enum Min<E: Engine, T: Render<E>> {
    /// Enforce minimum width
    X(E::Unit, T),
    /// Enforce minimum height
    Y(E::Unit, T),
    /// Enforce minimum width and height
    XY(E::Unit, E::Unit, T),
}

/// Enforce maximum size of drawing area
pub enum Max<E: Engine, T: Render<E>> {
    /// Enforce maximum width
    X(E::Unit, T),
    /// Enforce maximum height
    Y(E::Unit, T),
    /// Enforce maximum width and height
    XY(E::Unit, E::Unit, T),
}

impl<E: Engine, T: Render<E>> Min<E, T> {
    pub fn inner (&self) -> &T {
        match self {
            Self::X(_, i) => i,
            Self::Y(_, i) => i,
            Self::XY(_, _, i) => i,
        }
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Min<E, T> {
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

impl<E: Engine, T: Render<E>> Max<E, T> {
    fn inner (&self) -> &T {
        match self {
            Self::X(_, i) => i,
            Self::Y(_, i) => i,
            Self::XY(_, _, i) => i,
        }
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Max<E, T> {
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
