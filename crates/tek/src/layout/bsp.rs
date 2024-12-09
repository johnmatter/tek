use crate::*;

impl<E: Engine> LayoutBspStatic<E> for E {}

pub trait LayoutBspStatic<E: Engine>: {
    fn over <A: Render<E>, B: Render<E>> (a: A, b: B) -> Over<E, A, B> {
        Over(Default::default(), a, b)
    }
    fn under <A: Render<E>, B: Render<E>> (a: A, b: B) -> Under<E, A, B> {
        Under(Default::default(), a, b)
    }
    fn to_north <A: Render<E>, B: Render<E>> (a: A, b: B) -> ToNorth<E, A, B> {
        ToNorth(None, a, b)
    }
    fn to_south <A: Render<E>, B: Render<E>> (a: A, b: B) -> ToSouth<E, A, B> {
        ToSouth(None, a, b)
    }
    fn to_east <A: Render<E>, B: Render<E>> (a: A, b: B) -> ToEast<E, A, B> {
        ToEast(None, a, b)
    }
    fn to_west <A: Render<E>, B: Render<E>> (a: A, b: B) -> ToWest<E, A, B> {
        ToWest(None, a, b)
    }
}

pub trait LayoutBspFixedStatic<E: Engine>: {
    fn to_north <A: Render<E>, B: Render<E>> (n: E::Unit, a: A, b: B) -> ToNorth<E, A, B> {
        ToNorth(Some(n), a, b)
    }
    fn to_south <A: Render<E>, B: Render<E>> (n: E::Unit, a: A, b: B) -> ToSouth<E, A, B> {
        ToSouth(Some(n), a, b)
    }
    fn to_east <A: Render<E>, B: Render<E>> (n: E::Unit, a: A, b: B) -> ToEast<E, A, B> {
        ToEast(Some(n), a, b)
    }
    fn to_west <A: Render<E>, B: Render<E>> (n: E::Unit, a: A, b: B) -> ToWest<E, A, B> {
        ToWest(Some(n), a, b)
    }
}

pub struct Over<E: Engine, A: Render<E>, B: Render<E>>(PhantomData<E>, A, B);

pub struct Under<E: Engine, A: Render<E>, B: Render<E>>(PhantomData<E>, A, B);

pub struct ToNorth<E: Engine, A: Render<E>, B: Render<E>>(Option<E::Unit>, A, B);

pub struct ToSouth<E: Engine, A: Render<E>, B: Render<E>>(Option<E::Unit>, A, B);

pub struct ToEast<E: Engine, A, B>(Option<E::Unit>, A, B);

pub struct ToWest<E: Engine, A: Render<E>, B: Render<E>>(Option<E::Unit>, A, B);

impl<E: Engine, A: Render<E>, B: Render<E>> Render<E> for Over<E, A, B> {
    fn min_size (&self, _: E::Size) -> Perhaps<E::Size> {
        todo!();
    }
    fn render (&self, _: &mut E::Output) -> Usually<()> {
        Ok(())
    }
}

impl<E: Engine, A: Render<E>, B: Render<E>> Render<E> for Under<E, A, B> {
    fn min_size (&self, _: E::Size) -> Perhaps<E::Size> {
        todo!();
    }
    fn render (&self, _: &mut E::Output) -> Usually<()> {
        Ok(())
    }
}

impl<E: Engine, A: Render<E>, B: Render<E>> Render<E> for ToNorth<E, A, B> {
    fn min_size (&self, _: E::Size) -> Perhaps<E::Size> {
        todo!();
    }
    fn render (&self, _: &mut E::Output) -> Usually<()> {
        Ok(())
    }
}

impl<E: Engine, A: Render<E>, B: Render<E>> Render<E> for ToSouth<E, A, B> {
    fn min_size (&self, _: E::Size) -> Perhaps<E::Size> {
        todo!();
    }
    fn render (&self, _: &mut E::Output) -> Usually<()> {
        Ok(())
    }
}

impl<E: Engine, A: Render<E>, B: Render<E>> Render<E> for ToWest<E, A, B> {
    fn min_size (&self, _: E::Size) -> Perhaps<E::Size> {
        todo!();
    }
    fn render (&self, _: &mut E::Output) -> Usually<()> {
        Ok(())
    }
}

impl<E: Engine, A: Render<E>, B: Render<E>> Render<E> for ToEast<E, A, B> {
    fn min_size (&self, _: E::Size) -> Perhaps<E::Size> {
        todo!();
    }
    fn render (&self, _: &mut E::Output) -> Usually<()> {
        Ok(())
    }
}
