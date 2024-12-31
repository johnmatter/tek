use crate::*;

/// A cardinal direction.
#[derive(Copy, Clone, PartialEq)]
pub enum Direction { North, South, West, East, }

pub use self::Direction::*;

impl Direction {
    pub fn is_north (&self) -> bool { matches!(self, Self::North) }
    pub fn is_south (&self) -> bool { matches!(self, Self::South) }
    pub fn is_east  (&self) -> bool { matches!(self, Self::West)  }
    pub fn is_west  (&self) -> bool { matches!(self, Self::East)  }
    /// Return next direction clockwise
    pub fn cw (&self) -> Self {
        match self {
            Self::North => Self::East,
            Self::South => Self::West,
            Self::West  => Self::North,
            Self::East  => Self::South,
        }
    }
    /// Return next direction counterclockwise
    pub fn ccw (&self) -> Self {
        match self {
            Self::North => Self::West,
            Self::South => Self::East,
            Self::West  => Self::South,
            Self::East  => Self::North,
        }
    }
    pub fn split_fixed <N: Coordinate> (self, area: impl Area<N>, a: N) -> ([N;4],[N;4]) {
        match self {
            North => (
                [area.x(), (area.y()+area.h()).minus(a), area.w(), a],
                [area.x(), area.y(), area.w(), area.h().minus(a)],
            ),
            South => (
                [area.x(), area.y(), area.w(), a],
                [area.x(), area.y() + a, area.w(), area.h().minus(a)],
            ),
            East => (
                [area.x(), area.y(), a, area.h()],
                [area.x() + a, area.y(), area.w().minus(a), area.h()],
            ),
            West => (
                [area.x() + area.w() - a, area.y(), a, area.h()],
                [area.x(), area.y(), area.w() - a, area.h()],
            ),
        }
    }
}

/// Renders multiple things on top of each other,
#[macro_export] macro_rules! lay {
    ($($expr:expr),* $(,)?) => {{
        let bsp = ();
        $(let bsp = Bsp::b(bsp, $expr);)*;
        bsp
    }}
}

/// Stack southward.
#[macro_export] macro_rules! col {
    ($($expr:expr),* $(,)?) => {{
        let bsp = ();
        $(let bsp = Bsp::s(bsp, $expr);)*;
        bsp
    }};
}

/// Stack northward.
#[macro_export] macro_rules! col_up {
    ($($expr:expr),* $(,)?) => {{
        let bsp = ();
        $(let bsp = Bsp::n(bsp, $expr);)*;
        bsp
    }}
}

/// Stack eastward.
#[macro_export] macro_rules! row {
    ($($expr:expr),* $(,)?) => {{
        let bsp = ();
        $(let bsp = Bsp::e(bsp, $expr);)*;
        bsp
    }};
}

pub enum Bsp<E: Engine, X: Content<E>, Y: Content<E>> {
    /// X is north of Y
    N(Option<f64>, Option<X>, Option<Y>),
    /// X is south of Y
    S(Option<f64>, Option<X>, Option<Y>),
    /// X is east of Y
    E(Option<f64>, Option<X>, Option<Y>),
    /// X is west of Y
    W(Option<f64>, Option<X>, Option<Y>),
    /// X is above Y
    A(Option<X>, Option<Y>),
    /// X is below Y
    B(Option<X>, Option<Y>),
    /// Should be avoided.
    Null(PhantomData<E>),
}

impl<E: Engine, X: Content<E>, Y: Content<E>> Bsp<E, X, Y> {
    pub fn n (x: X, y: Y) -> Self { Self::N(None, Some(x), Some(y)) }
    pub fn s (x: X, y: Y) -> Self { Self::S(None, Some(x), Some(y)) }
    pub fn e (x: X, y: Y) -> Self { Self::E(None, Some(x), Some(y)) }
    pub fn w (x: X, y: Y) -> Self { Self::W(None, Some(x), Some(y)) }
    pub fn a (x: X, y: Y) -> Self { Self::A(Some(x), Some(y)) }
    pub fn b (x: X, y: Y) -> Self { Self::B(Some(x), Some(y)) }
}

impl<E: Engine, X: Content<E>, Y: Content<E>> Default for Bsp<E, X, Y> {
    fn default () -> Self {
        Self::Null(Default::default())
    }
}

impl<E: Engine, X: Content<E>, Y: Content<E>> Content<E> for Bsp<E, X, Y> {
    fn area (&self, outer: E::Area) -> E::Area {
        match self {
            Self::Null(_) => [0.into(), 0.into(), 0.into(), 0.into()].into(),
            Self::N(_, a, b) | Self::S(_, a, b) => {
                let a = a.area(outer);
                let b = b.area(outer);
                [a.x().min(b.x()), a.y().min(b.y()), a.w().max(b.w()), a.h() + b.h()].into()
            },
            Self::E(_, a, b) | Self::W(_, a, b) => {
                let a = a.area(outer);
                let b = b.area(outer);
                [a.x().min(b.x()), a.y().min(b.y()), a.w() + b.w(), a.h().max(b.h())].into()
            },
            Self::A(a, b)    | Self::B(a, b)    => {
                let a = a.area(outer);
                let b = b.area(outer);
                [a.x().min(b.x()), a.y().min(b.y()), a.w().max(b.w()), a.h().max(b.h())].into()
            }
        }
    }
    fn render (&self, to: &mut E::Output) {
        let n = E::Area::zero();
        let area = to.area();
        match self {
            Self::S(p, a, b) => {
                let s_a = a.area(area);
                let _ = b.area(area);
                let h = s_a.h().into();
                to.place(to.area().clip_h(h).into(), a);
                to.place(to.area().shrink_y(h).push_y(h).into(), b);
            },
            Self::E(p, a, b) => {
                let s_a = a.area(area);
                let _ = b.area(area);
                let w = s_a.w().into();
                to.place(to.area().clip_w(w).into(), a);
                to.place(to.area().push_x(w).shrink_x(w).into(), b);
            },
            Self::W(p, a, b) => {
                let s_a = a.area(area);
                let _ = b.area(area);
                let w = (to.area().w() - s_a.w()).into();
                to.place(to.area().push_x(w).into(),   a);
                to.place(to.area().shrink_x(w).into(), b);
            },
            Self::N(p, a, b) => {
                let s_a = a.area(area);
                let _ = b.area(area);
                let h = to.area().h() - s_a.h();
                to.place(to.area().push_y(h).into(),   a);
                to.place(to.area().shrink_y(h).into(), b);
            },
            _ => todo!()
        }
    }
}
