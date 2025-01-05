use crate::*;
/// Build a [Render]able out of other [Render]ables,
/// then apply optional custom render/layout on top.
pub trait Content<E: Engine>: Send + Sync + Sized {
    fn content (&self) -> impl Render<E> { () }
    fn layout (&self, area: E::Area) -> E::Area { self.content().layout(area) }
    fn render (&self, output: &mut E::Output) { self.content().render(output) }
}
impl<'a, E: Engine> Content<E> for Box<dyn Render<E> + 'a> {
    fn content (&self) -> impl Render<E> { self }
}
impl<'a, E: Engine> Content<E> for Box<dyn Render<E> + Send + Sync + 'a> {
    fn content (&self) -> impl Render<E> { self }
}
impl<E: Engine> Content<E> for &(dyn Render<E> + '_) {
    fn content (&self) -> impl Render<E> { self }
}
