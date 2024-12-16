use crate::*;

pub enum Bsp<E: Engine, X: Render<E>, Y: Render<E>> {
    /// X is north of Y
    N(Option<X>, Option<Y>),
    /// X is south of Y
    S(Option<X>, Option<Y>),
    /// X is east of Y
    E(Option<X>, Option<Y>),
    /// X is west of Y
    W(Option<X>, Option<Y>),
    /// X is above Y
    A(Option<X>, Option<Y>),
    /// X is below Y
    B(Option<X>, Option<Y>),
    /// Should be avoided.
    Null(PhantomData<E>),
}

render!(|self:Bsp<E: Engine, X: Render<E>, Y: Render<E>>|match self {
    Bsp::Null(_) => { () },
    Bsp::N(a, b) => { todo!("") },
    Bsp::S(a, b) => { todo!("") },
    Bsp::E(a, b) => { todo!("") },
    Bsp::W(a, b) => { todo!("") },
    Bsp::A(a, b) => { todo!("") },
    Bsp::B(a, b) => { todo!("") },
});

impl<E: Engine, X: Render<E>, Y: Render<E>> Bsp<E, X, Y> {
    pub fn new (x: X)       -> Self { Self::A(Some(x), None)    }
    pub fn n   (x: X, y: Y) -> Self { Self::N(Some(x), Some(y)) }
    pub fn s   (x: X, y: Y) -> Self { Self::S(Some(x), Some(y)) }
    pub fn e   (x: X, y: Y) -> Self { Self::E(Some(x), Some(y)) }
    pub fn w   (x: X, y: Y) -> Self { Self::W(Some(x), Some(y)) }
    pub fn a   (x: X, y: Y) -> Self { Self::A(Some(x), Some(y)) }
    pub fn b   (x: X, y: Y) -> Self { Self::B(Some(x), Some(y)) }
}

impl<E: Engine, X: Render<E>, Y: Render<E>> Default for Bsp<E, X, Y> {
    fn default () -> Self {
        Self::Null(Default::default())
    }
}

///////////////////////////////////////////////////////////////////////////////////////////////////

//impl<E: Engine> LayoutBspStatic<E> for E {}

//pub trait LayoutBspStatic<E: Engine>: {
    //fn n <A: Render<E>, B: Render<E>> (a: A, b: B) -> ToNorth<E, A, B> {
        //ToNorth(None, a, b)
    //}
    //fn s <A: Render<E>, B: Render<E>> (a: A, b: B) -> ToSouth<E, A, B> {
        //ToSouth(None, a, b)
    //}
    //fn e <A: Render<E>, B: Render<E>> (a: A, b: B) -> ToEast<E, A, B> {
        //ToEast(None, a, b)
    //}
    //fn w <A: Render<E>, B: Render<E>> (a: A, b: B) -> ToWest<E, A, B> {
        //ToWest(None, a, b)
    //}
    //fn i <A: Render<E>, B: Render<E>> (a: A, b: B) -> Over<E, A, B> {
        //Over(Default::default(), a, b)
    //}
    //fn o <A: Render<E>, B: Render<E>> (a: A, b: B) -> Under<E, A, B> {
        //Under(Default::default(), a, b)
    //}
//}

//pub trait LayoutBspFixedStatic<E: Engine>: {
    //fn to_north <A: Render<E>, B: Render<E>> (n: E::Unit, a: A, b: B) -> ToNorth<E, A, B> {
        //ToNorth(Some(n), a, b)
    //}
    //fn to_south <A: Render<E>, B: Render<E>> (n: E::Unit, a: A, b: B) -> ToSouth<E, A, B> {
        //ToSouth(Some(n), a, b)
    //}
    //fn to_east <A: Render<E>, B: Render<E>> (n: E::Unit, a: A, b: B) -> ToEast<E, A, B> {
        //ToEast(Some(n), a, b)
    //}
    //fn to_west <A: Render<E>, B: Render<E>> (n: E::Unit, a: A, b: B) -> ToWest<E, A, B> {
        //ToWest(Some(n), a, b)
    //}
//}

//pub struct Over<E: Engine, A: Render<E>, B: Render<E>>(PhantomData<E>, A, B);

//pub struct Under<E: Engine, A: Render<E>, B: Render<E>>(PhantomData<E>, A, B);

//pub struct ToNorth<E: Engine, A: Render<E>, B: Render<E>>(Option<E::Unit>, A, B);

//pub struct ToSouth<E: Engine, A: Render<E>, B: Render<E>>(Option<E::Unit>, A, B);

//pub struct ToEast<E: Engine, A, B>(Option<E::Unit>, A, B);

//pub struct ToWest<E: Engine, A: Render<E>, B: Render<E>>(Option<E::Unit>, A, B);

//impl<E: Engine, A: Render<E>, B: Render<E>> Render<E> for Over<E, A, B> {
    //fn min_size (&self, _: E::Size) -> Perhaps<E::Size> {
        //todo!();
    //}
    //fn render (&self, _: &mut E::Output) -> Usually<()> {
        //Ok(())
    //}
//}

//impl<E: Engine, A: Render<E>, B: Render<E>> Render<E> for Under<E, A, B> {
    //fn min_size (&self, _: E::Size) -> Perhaps<E::Size> {
        //todo!();
    //}
    //fn render (&self, _: &mut E::Output) -> Usually<()> {
        //Ok(())
    //}
//}

//impl<E: Engine, A: Render<E>, B: Render<E>> Render<E> for ToNorth<E, A, B> {
    //fn min_size (&self, _: E::Size) -> Perhaps<E::Size> {
        //todo!();
    //}
    //fn render (&self, _: &mut E::Output) -> Usually<()> {
        //Ok(())
    //}
//}

//impl<E: Engine, A: Render<E>, B: Render<E>> Render<E> for ToSouth<E, A, B> {
    //fn min_size (&self, _: E::Size) -> Perhaps<E::Size> {
        //todo!();
    //}
    //fn render (&self, _: &mut E::Output) -> Usually<()> {
        //Ok(())
    //}
//}

//impl<E: Engine, A: Render<E>, B: Render<E>> Render<E> for ToWest<E, A, B> {
    //fn min_size (&self, _: E::Size) -> Perhaps<E::Size> {
        //todo!();
    //}
    //fn render (&self, _: &mut E::Output) -> Usually<()> {
        //Ok(())
    //}
//}

//impl<E: Engine, A: Render<E>, B: Render<E>> Render<E> for ToEast<E, A, B> {
    //fn min_size (&self, _: E::Size) -> Perhaps<E::Size> {
        //todo!();
    //}
    //fn render (&self, _: &mut E::Output) -> Usually<()> {
        //Ok(())
    //}
//}
