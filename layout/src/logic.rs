use crate::*;

/// Conditional rendering, in unary and binary forms.
pub struct Cond;

impl Cond {
    /// Show an item conditionally.
    pub fn when <E: Engine> (cond: bool, item: Box<dyn Layout<E>>) -> When<E> {
        When(cond, item)
    }
    /// Show either of two items.
    pub fn either <E: Engine> (cond: bool, a: Box<dyn Layout<E>>, b: Box<dyn Layout<E>>) -> Either<E> {
        Either(cond, a, b)
    }
}

pub struct When<E>(bool, Box<dyn Layout<E>>);
impl<E: Engine> Layout<E> for When<E> {
    fn layout (self, _: &mut E::Output) -> Option<Box<dyn Layout<E>>> {
        if self.0 { Some(self.1) } else { None }
    }
}

pub struct Either<E: Engine>(bool, Box<dyn Layout<E>>, Box<dyn Layout<E>>);
impl<E: Engine> Layout<E> for Either<E> {
    fn layout (self, _: &mut E::Output) -> Option<Box<dyn Layout<E>>> {
        Some(if self.0 { self.1 } else { self.2 })
    }
}
