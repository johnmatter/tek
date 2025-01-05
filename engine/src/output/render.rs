use crate::*;

/// Custom layout and rendering.
pub trait Render<E: Engine>: Send + Sync {
    fn layout (&self, area: E::Area) -> E::Area;
    fn render (&self, output: &mut E::Output);
}

impl<E: Engine, C: Content<E>> Render<E> for C {
    fn layout (&self, area: E::Area) -> E::Area { Content::layout(self, area) }
    fn render (&self, output: &mut E::Output) { Content::render(self, output) }
}
