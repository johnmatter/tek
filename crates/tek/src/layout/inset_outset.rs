use crate::*;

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
    _Unused(PhantomData<E>),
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
            _ => unreachable!(),
        }
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Inset<E, T> {
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        match self {
            Self::X(x, inner) => E::push_x(*x, E::shrink_x(*x, inner)),
            Self::Y(y, inner) => E::push_y(*y, E::shrink_y(*y, inner)),
            Self::XY(x, y, inner) => E::push_xy(*x, *y, E::shrink_xy(*x, *y, inner)),
            _ => unreachable!(),
        }.render(to)
    }
}

/// Grow on each side
pub enum Outset<E: Engine, T: Render<E>> {
    _Unused(PhantomData<E>),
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
            _ => unreachable!(),
        }
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Outset<E, T> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        match *self {
            Self::X(x, ref inner) => E::grow_x(x + x, inner),
            Self::Y(y, ref inner) => E::grow_y(y + y, inner),
            Self::XY(x, y, ref inner) => E::grow_xy(x + x, y + y, inner),
            _ => unreachable!(),
        }.min_size(to)
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        match *self {
            Self::X(x, ref inner) => E::push_x(x, inner),
            Self::Y(y, ref inner) => E::push_y(y, inner),
            Self::XY(x, y, ref inner) => E::push_xy(x, y, inner),
            _ => unreachable!(),
        }.render(to)
    }
}
