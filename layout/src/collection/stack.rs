use crate::*;

pub struct Stack<E: Engine, F: CollectCallback<E>>(pub F, pub Direction, PhantomData<E>);

impl<E: Engine, F: CollectCallback<E>> Stack<E, F> {
    #[inline] pub fn new (direction: Direction, build: F) -> Self {
        Self(build, direction, Default::default())
    }
    #[inline] pub fn right (build: F) -> Self {
        Self::new(East, build)
    }
    #[inline] pub fn down (build: F) -> Self {
        Self::new(South, build)
    }
    #[inline] pub fn up (build: F) -> Self {
        Self::new(North, build)
    }
}

#[macro_export] macro_rules! col {
    ([$($expr:expr),* $(,)?]) => {
        Stack::down(move|add|{ $(add(&$expr)?;)* Ok(()) })
    };
    (![$($expr:expr),* $(,)?]) => {
        Stack::down(|add|{ $(add(&$expr)?;)* Ok(()) })
    };
    ($expr:expr) => {
        Stack::down($expr)
    };
    ($pat:pat in $collection:expr => $item:expr) => {
        Stack::down(move|add|{ for $pat in $collection { add(&$item)?; } Ok(()) })
    };
}

#[macro_export] macro_rules! col_up {
    ([$($expr:expr),* $(,)?]) => {
        Stack::up(move|add|{ $(add(&$expr)?;)* Ok(()) })
    };
    (![$($expr:expr),* $(,)?]) => {
        Stack::up(|add|{ $(add(&$expr)?;)* Ok(()) })
    };
    ($expr:expr) => {
        Stack::up(expr)
    };
    ($pat:pat in $collection:expr => $item:expr) => {
        Stack::up(move |add|{ for $pat in $collection { add(&$item)?; } Ok(()) })
    };
}

#[macro_export] macro_rules! row {
    ([$($expr:expr),* $(,)?]) => {
        Stack::right(move|add|{ $(add(&$expr)?;)* Ok(()) })
    };
    (![$($expr:expr),* $(,)?]) => {
        Stack::right(|add|{ $(add(&$expr)?;)* Ok(()) })
    };
    ($expr:expr) => {
        Stack::right($expr)
    };
    ($pat:pat in $collection:expr => $item:expr) => {
        Stack::right(move|add|{ for $pat in $collection { add(&$item)?; } Ok(()) })
    };
}


