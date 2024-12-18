use crate::*;

impl<E: Engine, I: Iterator<Item=T>+Send+Sync, T, R: Render<E>> LayoutMapReduce<E, I, T, R> for E {}

pub trait LayoutMapReduce<E: Engine, I: Iterator<Item = T>+Send+Sync, T, R: Render<E>> {
    fn map <F: Fn(T)->R> (iterator: I, callback: F) -> Map<E, T, I, R, F> {
        Map(Default::default(), iterator, callback)
    }
    fn reduce <F: Fn(&dyn Render<E>, T)->R+Send+Sync> (iterator: I, callback: F) -> Reduce<E, T, I, R, F> {
        Reduce(Default::default(), iterator, callback)
    }
}

pub struct Map<E: Engine, T, I: Iterator<Item=T>, R: Render<E>, F: Fn(T)->R>(
    PhantomData<E>,
    I,
    F
);

pub struct Reduce<E: Engine, T, I: Iterator<Item=T>, R: Render<E>, F: Fn(&dyn Render<E>, T)->R>(
    PhantomData<(E, R)>,
    I,
    F
);

impl<E: Engine, T, I: Iterator<Item=T>+Send+Sync, R: Render<E>, F: Fn(&dyn Render<E>, T)->R+Send+Sync> Render<E> for Reduce<E, T, I, R, F> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        todo!()
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        todo!()
    }
}
