use crate::*;

/// Entry point for main loop
pub trait App<T: Engine> {
    fn run (self, context: T) -> Usually<T>;
}

/// Platform backend.
pub trait Engine: Send + Sync + Sized {
    fn setup (&mut self) -> Usually<()> { Ok(()) }
    fn exited (&self) -> bool;
    fn teardown (&mut self) -> Usually<()> { Ok(()) }

    /// Unit of distance.
    type Unit: Number;
    type Area: Area<Self::Unit> + From<[Self::Unit;4]> + Debug;

    type HandleInput;
    type Handled;
    type RenderInput;
    type Rendered;

    // FIXME
    fn area (&self) -> Self::Area;
    // FIXME
    fn with_area (&mut self, x: Self::Unit, y: Self::Unit, w: Self::Unit, h: Self::Unit)
        -> &mut Self;
    // FIXME
    fn render_in (
        &mut self, area: Self::Area, widget: &impl Widget<Engine = Self>
    ) -> Perhaps<Self::Area>;
}

submod! {
    collect
    component
    exit
    focus
    handle
    keymap
    layout
    //render
}
