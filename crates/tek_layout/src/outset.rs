use crate::*;

impl<E: Engine, W: Render<E>> LayoutOutset<E> for W {}

pub trait LayoutOutset<E: Engine>: Render<E> + Sized {
    fn outset_x (self, x: E::Unit) -> Outset<E, Self> {
        Outset::X(x, self)
    }
    fn outset_y (self, y: E::Unit) -> Outset<E, Self> {
        Outset::Y(y, self)
    }
    fn outset_xy (self, x: E::Unit, y: E::Unit) -> Outset<E, Self> {
        Outset::XY(x, y, self)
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
            Self::X(x, ref inner) => (inner as &dyn Render<E>).grow_x(x + x),
            Self::Y(y, ref inner) => (inner as &dyn Render<E>).grow_y(y + y),
            Self::XY(x, y, ref inner) => (inner as &dyn Render<E>).grow_xy(x + x, y + y),
            _ => unreachable!(),
        }.min_size(to)
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        match *self {
            Self::X(x, ref inner) => (inner as &dyn Render<E>).push_x(x),
            Self::Y(y, ref inner) => (inner as &dyn Render<E>).push_y(y),
            Self::XY(x, y, ref inner) => (inner as &dyn Render<E>).push_xy(x, y),
            _ => unreachable!(),
        }.render(to)
    }
}
