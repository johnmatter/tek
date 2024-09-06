use crate::*;

/// Entry point for main loop
pub trait App<T: Engine> {
    fn run (self, context: T) -> Usually<T>;
}

/// Platform backend.
pub trait Engine: Sized {
    fn setup (&mut self) -> Usually<()> { Ok(()) }
    fn exited (&self) -> bool;
    fn teardown (&mut self) -> Usually<()> { Ok(()) }

    type HandleInput;
    fn handle (&self, _: &mut impl Handle<Self>) -> Usually<()> where Self: Sized;
    type Handled;

    type RenderInput;
    fn render (&mut self, _: &impl Render<Self>) -> Usually<()> where Self: Sized;
    type Rendered;
}

pub trait HandleContext {}

pub trait RenderContext {}

submod! {
    exit
    focus
    handle
    keymap
    render
}
