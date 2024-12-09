use crate::*;

impl<E: Engine> LayoutShrinkGrow<E> for E {}

pub trait LayoutShrinkGrow<E: Engine> {
    fn shrink_x <W: Render<E>> (x: E::Unit, w: W) -> Shrink<E, W> {
        Shrink::X(x, w)
    }
    fn shrink_y <W: Render<E>> (y: E::Unit, w: W) -> Shrink<E, W> {
        Shrink::Y(y, w)
    }
    fn shrink_xy <W: Render<E>> (x: E::Unit, y: E::Unit, w: W) -> Shrink<E, W> {
        Shrink::XY(x, y, w)
    }
    fn grow_x <W: Render<E>> (x: E::Unit, w: W) -> Grow<E, W> {
        Grow::X(x, w)
    }
    fn grow_y <W: Render<E>> (y: E::Unit, w: W) -> Grow<E, W> {
        Grow::Y(y, w)
    }
    fn grow_xy <W: Render<E>> (x: E::Unit, y: E::Unit, w: W) -> Grow<E, W> {
        Grow::XY(x, y, w)
    }
}

/// Shrink drawing area
pub enum Shrink<E: Engine, T: Render<E>> {
    /// Decrease width
    X(E::Unit, T),
    /// Decrease height
    Y(E::Unit, T),
    /// Decrease width and height
    XY(E::Unit, E::Unit, T),
}

/// Expand drawing area
pub enum Grow<E: Engine, T: Render<E>> {
    /// Increase width
    X(E::Unit, T),
    /// Increase height
    Y(E::Unit, T),
    /// Increase width and height
    XY(E::Unit, E::Unit, T)
}

impl<E: Engine, T: Render<E>> Shrink<E, T> {
    fn inner (&self) -> &T {
        match self {
            Self::X(_, i) => i,
            Self::Y(_, i) => i,
            Self::XY(_, _, i) => i,
            _ => unreachable!(),
        }
    }
}

impl<E: Engine, T: Render<E>> Grow<E, T> {
    fn inner (&self) -> &T {
        match self {
            Self::X(_, i) => i,
            Self::Y(_, i) => i,
            Self::XY(_, _, i) => i,
        }
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Shrink<E, T> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        Ok(self.inner().min_size(to)?.map(|to|match *self {
            Self::X(w, _)     => [
                if to.w() > w { to.w() - w } else { 0.into() },
                to.h()
            ],
            Self::Y(h, _)     => [
                to.w(),
                if to.h() > h { to.h() - h } else { 0.into() }
            ],
            Self::XY(w, h, _) => [
                if to.w() > w { to.w() - w } else { 0.into() },
                if to.h() > h { to.h() - h } else { 0.into() }
            ],
        }.into()))
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        Ok(self.min_size(to.area().wh().into())?
            .map(|size|to.render_in(to.area().clip(size).into(), self.inner()))
            .transpose()?.unwrap_or(()))
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Grow<E, T> {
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
