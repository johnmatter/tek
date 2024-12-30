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

pub enum Fill<E: Engine, W: Render<E>> {
    _Unused(PhantomData<E>),
    X(W),
    Y(W),
    XY(W),
}

impl<E: Engine, W: Render<E>> Fill<E, W> {
    fn inner (&self) -> &W {
        match self {
            Self::X(inner)  => &inner,
            Self::Y(inner)  => &inner,
            Self::XY(inner) => &inner,
            _ => unreachable!(),
        }
    }
    pub fn w (fill: W) -> Self {
        Self::X(fill)
    }
    pub fn h (fill: W) -> Self {
        Self::Y(fill)
    }
    pub fn wh (fill: W) -> Self {
        Self::XY(fill)
    }
}

impl<E: Engine, W: Render<E>> Render<E> for Fill<E, W> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        let area = self.inner().min_size(to.into())?;
        if let Some(area) = area {
            Ok(Some(match self {
                Self::X(_)  => [to.w().into(), area.h()],
                Self::Y(_)  => [area.w(), to.h().into()],
                Self::XY(_) => [to.w().into(), to.h().into()],
                _ => unreachable!(),
            }.into()))
        } else {
            Ok(None)
        }
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        self.inner().render(to)
    }
}

/// Enforce fixed size of drawing area
pub enum Fixed<E: Engine, T: Render<E>> {
    _Unused(PhantomData<E>),
    /// Enforce fixed width
    X(E::Unit, T),
    /// Enforce fixed height
    Y(E::Unit, T),
    /// Enforce fixed width and height
    XY(E::Unit, E::Unit, T),
}

impl<E: Engine, T: Render<E>> Fixed<E, T> {
    pub fn inner (&self) -> &T {
        match self {
            Self::X(_, i) => i,
            Self::Y(_, i) => i,
            Self::XY(_, _, i) => i,
            _ => unreachable!(),
        }
    }
    pub fn w (x: E::Unit, w: T) -> Self {
        Self::X(x, w)
    }
    pub fn h (y: E::Unit, w: T) -> Self {
        Self::Y(y, w)
    }
    pub fn wh (x: E::Unit, y: E::Unit, w: T) -> Self {
        Self::XY(x, y, w)
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Fixed<E, T> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        Ok(match self {
            Self::X(w, _) =>
                if to.w() >= *w { Some([*w, to.h()].into()) } else { None },
            Self::Y(h, _) =>
                if to.h() >= *h { Some([to.w(), *h].into()) } else { None },
            Self::XY(w, h, _)
                => if to.w() >= *w && to.h() >= *h { Some([*w, *h].into()) } else { None },
            _ => unreachable!(),
        })
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        // 🡘  🡙 ←🡙→
        if let Some(size) = self.min_size(to.area().wh().into())? {
            to.render_in(to.area().clip(size).into(), self.inner())
        } else {
            Ok(())
        }
    }
}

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
