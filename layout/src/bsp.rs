use crate::*;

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
    North(Option<f64>, Option<X>, Option<Y>),
    /// X is south of Y
    South(Option<f64>, Option<X>, Option<Y>),
    /// X is east of Y
    East(Option<f64>, Option<X>, Option<Y>),
    /// X is west of Y
    West(Option<f64>, Option<X>, Option<Y>),
    /// X is above Y
    Above(Option<X>, Option<Y>),
    /// X is below Y
    Below(Option<X>, Option<Y>),
    /// Should be avoided.
    Null(PhantomData<E>),
}

impl<E: Engine, X: Content<E>, Y: Content<E>> Bsp<E, X, Y> {
    pub fn n (x: X, y: Y) -> Self { Self::North(None, Some(x), Some(y)) }
    pub fn s (x: X, y: Y) -> Self { Self::South(None, Some(x), Some(y)) }
    pub fn e (x: X, y: Y) -> Self { Self::East(None, Some(x), Some(y)) }
    pub fn w (x: X, y: Y) -> Self { Self::West(None, Some(x), Some(y)) }
    pub fn a (x: X, y: Y) -> Self { Self::Above(Some(x), Some(y)) }
    pub fn b (x: X, y: Y) -> Self { Self::Below(Some(x), Some(y)) }

    pub fn areas (&self, outer: E::Area) -> [E::Area;2] {
        let [x, y, w, h] = outer.xywh();
        match self {
            Self::Null(_) => [[x, y, 0.into(), 0.into()].into(), [x, y, 0.into(), 0.into()].into()],
            Self::Above(a, b) | Self::Below(a, b) => [a.layout(outer), b.layout(outer)],
            Self::North(_, a, b) => {
                let a = a.layout(outer);
                let b = b.layout([x, y, w, h.minus(a.h())].into());
                [a, b]
            }
            Self::South(_, a, b) => {
                let a = a.layout(outer);
                let b = b.layout([x, y + a.h(), w, h.minus(a.h())].into());
                [a, b]
            },
            Self::East(_, a, b) => {
                let a = a.layout(outer);
                let b = b.layout([x + a.w(), y, w.minus(a.w()), h].into());
                [a, b]
            },
            Self::West(_, a, b) => {
                let a = a.layout(outer);
                let b = b.layout([x, y, w.minus(a.w()), h].into());
                [a, b]
            },
        }
    }
}

impl<E: Engine, X: Content<E>, Y: Content<E>> Default for Bsp<E, X, Y> {
    fn default () -> Self {
        Self::Null(Default::default())
    }
}

impl<E: Engine, X: Content<E>, Y: Content<E>> Content<E> for Bsp<E, X, Y> {
    fn layout (&self, outer: E::Area) -> E::Area {
        let [a, b] = self.areas(outer);
        let [x, y] = outer.center();
        match self {
            Self::Null(_) =>
                [x, y, 0.into(), 0.into()],
            Self::North(_, _, _) =>
                [a.x().min(b.x()), a.y().min(b.y()), a.w().max(b.w()), a.h() + b.h()],
            Self::South(_, _, _) =>
                [a.x().min(b.x()), a.y().min(b.y()), a.w().max(b.w()), a.h() + b.h()],
            Self::East(_, _, _)  =>
                [a.x().min(b.x()), a.y().min(b.y()), a.w() + b.w(), a.h().max(b.h())],
            Self::West(_, _, _)  =>
                [a.x().min(b.x()), a.y().min(b.y()), a.w() + b.w(), a.h().max(b.h())],
            Self::Above(_, _) | Self::Below(_, _) =>
                [a.x().min(b.x()), a.y().min(b.y()), a.w().max(b.w()), a.h().max(b.h())]
        }.into()
    }
    fn render (&self, to: &mut E::Output) {
        let [area_a, area_b] = self.areas(to.area());
        match self {
            Self::North(_, a, b) |
            Self::South(_, a, b) |
            Self::East(_, a, b)  |
            Self::West(_, a, b)  |
            Self::Above(a, b)    |
            Self::Below(a, b) => {
                to.place(area_a, a);
                to.place(area_b, b);
            },
            _ => {},
        }
    }
}
