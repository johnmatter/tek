use crate::*;

/// Custom layout and rendering.
pub trait Render<E: Engine>: Send + Sync {
    fn layout (&self, area: E::Area) -> E::Area;
    fn render (&self, output: &mut E::Output);
    fn boxed <'a> (self) -> RenderBox<'a, E> where Self: Sized + 'a {
        Box::new(self) as RenderBox<'a, E>
    }
}
pub type RenderDyn<'a, Engine> = dyn Render<Engine> + 'a;
impl<'a, E: Engine> Content<E> for &RenderDyn<'a, E> where Self: Sized {
    fn content (&self) -> impl Render<E> { self }
}
pub type RenderBox<'a, E: Engine> = Box<RenderDyn<'a, E>>;
impl<'a, E: Engine> Content<E> for RenderBox<'a, E> {
    fn content (&self) -> impl Render<E> { self }
}
