use crate::*;

/// A UI component.
pub trait Component<E: Engine>: Render<E> + Handle<E> {}

/// Everything that implements [Render] and [Handle] is a [Component].
impl<E: Engine, C: Render<E> + Handle<E>> Component<E> for C {}

submod! {
    collect
    layered
    offset
    split
}
