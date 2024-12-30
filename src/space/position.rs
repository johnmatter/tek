use crate::*;

impl<E: Engine> LayoutPushPull<E> for E {}

pub trait LayoutPushPull<E: Engine> {
    fn push_x <W: Render<E>> (x: E::Unit, w: W) -> Push<E, W> {
        Push::X(x, w)
    }
    fn push_y <W: Render<E>> (y: E::Unit, w: W) -> Push<E, W> {
        Push::Y(y, w)
    }
    fn push_xy <W: Render<E>> (x: E::Unit, y: E::Unit, w: W) -> Push<E, W> {
        Push::XY(x, y, w)
    }
    fn pull_x <W: Render<E>> (x: E::Unit, w: W) -> Pull<E, W> {
        Pull::X(x, w)
    }
    fn pull_y <W: Render<E>> (y: E::Unit, w: W) -> Pull<E, W> {
        Pull::Y(y, w)
    }
    fn pull_xy <W: Render<E>> (x: E::Unit, y: E::Unit, w: W) -> Pull<E, W> {
        Pull::XY(x, y, w)
    }
}

/// Increment origin point of drawing area
pub enum Push<E: Engine, T: Render<E>> {
    /// Move origin to the right
    X(E::Unit, T),
    /// Move origin downwards
    Y(E::Unit, T),
    /// Move origin to the right and downwards
    XY(E::Unit, E::Unit, T),
}

impl<E: Engine, T: Render<E>> Push<E, T> {
    pub fn inner (&self) -> &T {
        match self {
            Self::X(_, i) => i,
            Self::Y(_, i) => i,
            Self::XY(_, _, i) => i,
        }
    }
    pub fn x (&self) -> E::Unit {
        match self {
            Self::X(x, _) => *x,
            Self::Y(_, _) => E::Unit::default(),
            Self::XY(x, _, _) => *x,
        }
    }
    pub fn y (&self) -> E::Unit {
        match self {
            Self::X(_, _) => E::Unit::default(),
            Self::Y(y, _) => *y,
            Self::XY(_, y, _) => *y,
        }
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Push<E, T> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        self.inner().min_size(to)
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        let area = to.area();
        Ok(self.min_size(area.wh().into())?
            .map(|size|to.render_in(match *self {
                Self::X(x, _)     => [area.x() + x, area.y(),     size.w(), size.h()],
                Self::Y(y, _)     => [area.x(),     area.y() + y, size.w(), size.h()],
                Self::XY(x, y, _) => [area.x() + x, area.y() + y, size.w(), size.h()],
            }.into(), self.inner())).transpose()?.unwrap_or(()))
    }
}

/// Decrement origin point of drawing area
pub enum Pull<E: Engine, T: Render<E>> {
    _Unused(PhantomData<E>),
    /// Move origin to the right
    X(E::Unit, T),
    /// Move origin downwards
    Y(E::Unit, T),
    /// Move origin to the right and downwards
    XY(E::Unit, E::Unit, T),
}

impl<E: Engine, T: Render<E>> Pull<E, T> {
    pub fn inner (&self) -> &T {
        match self {
            Self::X(_, i) => i,
            Self::Y(_, i) => i,
            Self::XY(_, _, i) => i,
            _ => unreachable!(),
        }
    }
    pub fn x (&self) -> E::Unit {
        match self {
            Self::X(x, _) => *x,
            Self::Y(_, _) => E::Unit::default(),
            Self::XY(x, _, _) => *x,
            _ => unreachable!(),
        }
    }
    pub fn y (&self) -> E::Unit {
        match self {
            Self::X(_, _) => E::Unit::default(),
            Self::Y(y, _) => *y,
            Self::XY(_, y, _) => *y,
            _ => unreachable!(),
        }
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Pull<E, T> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        self.inner().min_size(to)
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        let area = to.area();
        Ok(self.min_size(area.wh().into())?
            .map(|size|to.render_in(match *self {
                Self::X(x, _)     => [area.x().minus(x), area.y(),          size.w(), size.h()],
                Self::Y(y, _)     => [area.x(),     area.y().minus(y),      size.w(), size.h()],
                Self::XY(x, y, _) => [area.x().minus(x), area.y().minus(y), size.w(), size.h()],
                _ => unreachable!(),
            }.into(), self.inner())).transpose()?.unwrap_or(()))
    }
}


impl<E: Engine + LayoutPushPull<E> + LayoutShrinkGrow<E>> LayoutInsetOutset<E> for E {}

pub trait LayoutInsetOutset<E: Engine>: LayoutPushPull<E> + LayoutShrinkGrow<E> {
    fn inset_x <W: Render<E>> (x: E::Unit, w: W) -> Inset<E, W> {
        Inset::X(x, w)
    }
    fn inset_y <W: Render<E>> (y: E::Unit, w: W) -> Inset<E, W> {
        Inset::Y(y, w)
    }
    fn inset_xy <W: Render<E>> (x: E::Unit, y: E::Unit, w: W) -> Inset<E, W> {
        Inset::XY(x, y, w)
    }
    fn outset_x <W: Render<E>> (x: E::Unit, w: W) -> Outset<E, W> {
        Outset::X(x, w)
    }
    fn outset_y <W: Render<E>> (y: E::Unit, w: W) -> Outset<E, W> {
        Outset::Y(y, w)
    }
    fn outset_xy <W: Render<E>> (x: E::Unit, y: E::Unit, w: W) -> Outset<E, W> {
        Outset::XY(x, y, w)
    }
}

/// Shrink from each side
pub enum Inset<E: Engine, T> {
    /// Decrease width
    X(E::Unit, T),
    /// Decrease height
    Y(E::Unit, T),
    /// Decrease width and height
    XY(E::Unit, E::Unit, T),
}

impl<E: Engine, T: Render<E>> Inset<E, T> {
    pub fn inner (&self) -> &T {
        match self {
            Self::X(_, i) => i,
            Self::Y(_, i) => i,
            Self::XY(_, _, i) => i,
        }
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Inset<E, T> {
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        match self {
            Self::X(x, inner) => E::push_x(*x, E::shrink_x(*x, inner)),
            Self::Y(y, inner) => E::push_y(*y, E::shrink_y(*y, inner)),
            Self::XY(x, y, inner) => E::push_xy(*x, *y, E::shrink_xy(*x, *y, inner)),
        }.render(to)
    }
}

/// Grow on each side
pub enum Outset<E: Engine, T: Render<E>> {
    /// Increase width
    X(E::Unit, T),
    /// Increase height
    Y(E::Unit, T),
    /// Increase width and height
    XY(E::Unit, E::Unit, T),
}


impl<E: Engine, T: Render<E>> Outset<E, T> {
    pub fn inner (&self) -> &T {
        match self {
            Self::X(_, i) => i,
            Self::Y(_, i) => i,
            Self::XY(_, _, i) => i,
        }
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Outset<E, T> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        match *self {
            Self::X(x, ref inner) => E::grow_x(x + x, inner),
            Self::Y(y, ref inner) => E::grow_y(y + y, inner),
            Self::XY(x, y, ref inner) => E::grow_xy(x + x, y + y, inner),
        }.min_size(to)
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        match *self {
            Self::X(x, ref inner) => E::push_x(x, inner),
            Self::Y(y, ref inner) => E::push_y(y, inner),
            Self::XY(x, y, ref inner) => E::push_xy(x, y, inner),
        }.render(to)
    }
}
