//! Groupings of elements.

mod bsp;    pub use self::bsp::*;
mod split;  pub use self::split::*;
mod stack;  pub use self::stack::*;

use crate::*;

/// A function or closure that emits renderables.
pub trait Collector<E: Engine>: Send + Sync + Fn(&mut dyn FnMut(&dyn Content<E>)) {}

/// Any function or closure that emits renderables for the given engine matches [CollectCallback].
impl<E, F> Collector<E> for F
where E: Engine, F: Send + Sync + Fn(&mut dyn FnMut(&dyn Content<E>)) {}

pub struct Map<E, T, I, R, F>(PhantomData<E>, I, F)
    where E: Engine, I: Iterator<Item = T>, R: Content<E>, F: Fn(T)->R;

pub struct Reduce<E, T, I, R, F>(PhantomData<(E, R)>, I, F)
    where E: Engine, I: Iterator<Item = T>, R: Content<E>, F: Fn(&dyn Content<E>, T)->R;

impl<E: Engine, T, I: Iterator<Item=T>+Send+Sync, R: Content<E>, F: Fn(&dyn Content<E>, T)->R+Send+Sync> Content<E> for Reduce<E, T, I, R, F> {
    fn render (&self, _to: &mut E::Output) {
        todo!()
    }
}

/// Conditional rendering, in unary and binary forms.
pub struct Cond;

impl Cond {
    /// Content `item` when `cond` is true.
    pub fn when <E: Engine, A: Content<E>> (cond: bool, item: A) -> When<E, A> {
        When(cond, item, Default::default())
    }
    /// Content `item` if `cond` is true, otherwise render `other`.
    pub fn either <E: Engine, A: Content<E>, B: Content<E>> (cond: bool, a: A, b: B) -> Either<E, A, B> {
        Either(cond, a, b, Default::default())
    }
}

/// Contents `self.1` when `self.0` is true.
pub struct When<E: Engine, A>(bool, A, PhantomData<E>);

impl<E: Engine, A: Content<E>> Content<E> for When<E, A> {
    fn area (&self, to: E::Area) -> E::Area {
        let Self(cond, item, ..) = self;
        let mut area = E::Area::zero();
        if *cond {
            let item_area = item.area(to);
            area[0] = item_area.x();
            area[1] = item_area.y();
            area[2] = item_area.w();
            area[3] = item_area.h();
        }
        area.into()
    }
    fn render (&self, to: &mut E::Output) {
        let Self(cond, item, ..) = self;
        if *cond { item.render(to) }
    }
}

/// Contents `self.1` when `self.0` is true, otherwise renders `self.2`
pub struct Either<E: Engine, A, B>(bool, A, B, PhantomData<E>);

impl<E: Engine, A: Content<E>, B: Content<E>> Content<E> for Either<E, A, B> {
    fn area (&self, to: E::Area) -> E::Area {
        let Self(cond, a, b, ..) = self;
        if *cond { a.area(to) } else { b.area(to) }
    }
    fn render (&self, to: &mut E::Output) {
        let Self(cond, a, b, ..) = self;
        if *cond { a.render(to) } else { b.render(to) }
    }
}
