use crate::*;
/// Build a [Render]able out of other [Render]ables,
/// then apply optional custom render/layout on top.
pub trait Content<E: Engine>: Send + Sync + Sized {
    fn content (&self) -> impl Render<E> { () }
    fn layout (&self, area: E::Area) -> E::Area { self.content().layout(area) }
    fn render (&self, output: &mut E::Output) { self.content().render(output) }
}
impl<E: Engine, C: Content<E>> Render<E> for C {
    fn layout (&self, area: E::Area) -> E::Area { Content::layout(self, area) }
    fn render (&self, output: &mut E::Output) { Content::render(self, output) }
}
