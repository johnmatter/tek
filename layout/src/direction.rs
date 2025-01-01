use crate::*;
pub use self::Direction::*;

/// A cardinal direction.
#[derive(Copy, Clone, PartialEq)]
pub enum Direction { North, South, East, West, Above, Below }

impl Direction {
    pub fn split_fixed <N: Coordinate> (self, area: impl Area<N>, a: N) -> ([N;4],[N;4]) {
        let [x, y, w, h] = area.xywh();
        match self {
            North => ([x, (y+h).minus(a), w, a], [x, y, w, h.minus(a)]),
            South => ([x, y, w, a], [x, y + a, w, h.minus(a)]),
            East  => ([x, y, a, h], [x + a, y, w.minus(a), h]),
            West  => ([(x+w).minus(a), y, a, h], [x, y, w - a, h]),
            Above | Below => (area.xywh(), area.xywh())
        }
    }
}

pub struct Bsp<E: Engine, X: Content<E>, Y: Content<E>>(Direction, X, Y, PhantomData<E>);

impl<E: Engine, A: Content<E>, B: Content<E>> Bsp<E, A, B> {
    pub fn n (a: A, b: B) -> Self { Self(North, a, b, Default::default()) }
    pub fn s (a: A, b: B) -> Self { Self(South, a, b, Default::default()) }
    pub fn e (a: A, b: B) -> Self { Self(East,  a, b, Default::default()) }
    pub fn w (a: A, b: B) -> Self { Self(West,  a, b, Default::default()) }
    pub fn a (a: A, b: B) -> Self { Self(Above, a, b, Default::default()) }
    pub fn b (a: A, b: B) -> Self { Self(Below, a, b, Default::default()) }
    pub fn contents (&self) -> (&A, &B) { (&self.1, &self.2) }
    pub fn areas (&self, outer: E::Area) -> [E::Area;2] {
        let [x, y, w, h] = outer.xywh();
        let (a, b) = self.contents();
        let a = a.layout(outer);
        let b = match self.0 {
            North => b.layout([x, y, w, h.minus(a.h())].into()),
            South => b.layout([x, y + a.h(), w, h.minus(a.h())].into()),
            East  => b.layout([x + a.w(), y, w.minus(a.w()), h].into()),
            West  => b.layout([x, y, w.minus(a.w()), h].into()),
            Above | Below => b.layout(outer),
        };
        [a, b]
    }
}

impl<E: Engine, A: Content<E>, B: Content<E>> Content<E> for Bsp<E, A, B> {
    fn layout (&self, outer: E::Area) -> E::Area {
        let [a, b] = self.areas(outer);
        let [ax, ay, aw, ah] = a.xywh();
        let [bx, by, bw, bh] = b.xywh();
        match self.0 {
            North | South => [ax.min(bx), ay.min(by), aw.max(bw), ah + bh   ],
            East  | West  => [ax.min(bx), ay.min(by), aw + bw,    ah.max(bh)],
            Above | Below => [ax.min(bx), ay.min(by), aw.max(bw), ah.max(bh)],
        }.into()
    }
    fn render (&self, to: &mut E::Output) {
        let [area_a, area_b] = self.areas(to.area());
        let (a, b) = self.contents();
        to.place(area_a, a);
        to.place(area_b, b);
    }
}

/// Renders multiple things on top of each other,
#[macro_export] macro_rules! lay {
    ($($expr:expr),* $(,)?) => {{ let bsp = (); $(let bsp = Bsp::b(bsp, $expr);)*; bsp }}
}

/// Stack southward.
#[macro_export] macro_rules! col {
    ($($expr:expr),* $(,)?) => {{ let bsp = (); $(let bsp = Bsp::s(bsp, $expr);)*; bsp }};
}

/// Stack northward.
#[macro_export] macro_rules! col_up {
    ($($expr:expr),* $(,)?) => {{ let bsp = (); $(let bsp = Bsp::n(bsp, $expr);)*; bsp }}
}

/// Stack eastward.
#[macro_export] macro_rules! row {
    ($($expr:expr),* $(,)?) => {{ let bsp = (); $(let bsp = Bsp::e(bsp, $expr);)*; bsp }};
}
