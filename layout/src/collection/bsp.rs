use crate::*;

/// Renders multiple things on top of each other,
macro_rules! lay {
    ($($expr:expr),*) => {{
        let layers = ();
        $(let layers = Bsp::b(layers, $expr);)*;
        layers
    }}
}

/// Renders multiple things on top of each other,
macro_rules! col {
    ($($expr:expr),*) => {{
        let layers = ();
        $(let layers = Bsp::s(layers, $expr);)*;
        layers
    }}
}

pub enum Bsp<E: Engine, X: Content<E>, Y: Content<E>> {
    /// X is north of Y
    N(f64, Option<X>, Option<Y>),
    /// X is south of Y
    S(f64, Option<X>, Option<Y>),
    /// X is east of Y
    E(f64, Option<X>, Option<Y>),
    /// X is west of Y
    W(f64, Option<X>, Option<Y>),
    /// X is above Y
    A(Option<X>, Option<Y>),
    /// X is below Y
    B(Option<X>, Option<Y>),
    /// Should be avoided.
    Null(PhantomData<E>),
}

impl<E: Engine, X: Content<E>, Y: Content<E>> Bsp<E, X, Y> {
    pub fn n (p: f64, x: X, y: Y) -> Self { Self::N(p, Some(x), Some(y)) }
    pub fn s (p: f64, x: X, y: Y) -> Self { Self::S(p, Some(x), Some(y)) }
    pub fn e (p: f64, x: X, y: Y) -> Self { Self::E(p, Some(x), Some(y)) }
    pub fn w (p: f64, x: X, y: Y) -> Self { Self::W(p, Some(x), Some(y)) }
    pub fn a (x: X, y: Y) -> Self { Self::A(Some(x), Some(y)) }
    pub fn b (x: X, y: Y) -> Self { Self::B(Some(x), Some(y)) }
}

impl<E: Engine, X: Content<E>, Y: Content<E>> Default for Bsp<E, X, Y> {
    fn default () -> Self {
        Self::Null(Default::default())
    }
}

impl<E: Engine, X: Content<E>, Y: Content<E>> Content<E> for Bsp<E, X, Y> {
    fn render (&self, to: &mut E::Output) {
        let n = E::Size::zero();
        let s = to.wh();
        match self {
            Self::Null(_) => {},
            //Self::S(p, a, b) => {
                //let s_a = a.min_size(s)?.unwrap_or(n);
                //let _ = b.min_size(s)?.unwrap_or(n);
                //let h = s_a.h().into();
                //to.render_in(to.area().clip_h(h).into(), a);
                //to.render_in(to.area().shrink_y(h).push_y(h).into(), b);
            //},
            //Self::E(p, a, b) => {
                //let s_a = a.min_size(s)?.unwrap_or(n);
                //let _ = b.min_size(s)?.unwrap_or(n);
                //let w = s_a.w().into();
                //to.render_in(to.area().clip_w(w).into(), a);
                //to.render_in(to.area().push_x(w).shrink_x(w).into(), b);
            //},
            //Self::W(p, a, b) => {
                //let s_a = a.min_size(s)?.unwrap_or(n);
                //let _ = b.min_size(s)?.unwrap_or(n);
                //let w = (to.area().w() - s_a.w()).into();
                //to.render_in(to.area().push_x(w).into(),   a);
                //to.render_in(to.area().shrink_x(w).into(), b);
            //},
            //Self::N(p, a, b) => {
                //let s_a = a.min_size(s)?.unwrap_or(n);
                //let _ = b.min_size(s)?.unwrap_or(n);
                //let h = to.area().h() - s_a.h();
                //to.render_in(to.area().push_y(h).into(),   a);
                //to.render_in(to.area().shrink_y(h).into(), b);
            //},
            _ => todo!()
        }
    }
}
