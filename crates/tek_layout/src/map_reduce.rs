use crate::*;

impl<E: Engine, I: Iterator<Item=T>, T, R: Render<E>> LayoutMapReduce<E, I, T, R> for E {}

pub trait LayoutMapReduce<E: Engine, I: Iterator<Item = T>, T, R: Render<E>> {
    fn map <F> (iterator: I, callback: F) -> Map<E, T, I, R, F>
    where
        F: Fn(T)->R
    {
        Map(Default::default(), iterator, callback)
    }
    fn reduce <F> (iterator: I, callback: F) -> Reduce<E, T, I, R, F>
    where
        F: Fn(R, T)->R
    {
        Reduce(Default::default(), iterator, callback)
    }
}

pub struct Map<E: Engine, T, I: Iterator<Item=T>, R: Render<E>, F: Fn(T)->R>(
    PhantomData<E>,
    I,
    F
);

pub struct Reduce<E: Engine, T, I: Iterator<Item=T>, R: Render<E>, F: Fn(R, T)->R>(
    PhantomData<(E, R)>,
    I,
    F
);
