use crate::*;

impl<E: Engine, W: Render<E>> LayoutDebug<E> for W {}

pub trait LayoutDebug<E: Engine>: Render<E> + Sized {
    fn debug (self) -> DebugOverlay<E, Self> {
        DebugOverlay(Default::default(), self)
    }
}

pub struct DebugOverlay<E: Engine, W: Render<E>>(PhantomData<E>, pub W);
