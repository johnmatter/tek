use crate::*;

pub struct Layered<'a, T, U>(Collection<'a, T, U>);

impl<'a, T, U> Layered<'a, T, U> {
    pub fn new () -> Self {
        Self(Collection::new())
    }
}

impl<'a, T, U> Collect<'a, T, U> for Layered<'a, T, U> {
    fn add_box (mut self, item: Box<dyn Render<'a, T, U> + 'a>) -> Self {
        self.0 = self.0.add_box(item);
        self
    }
    fn add_ref (mut self, item: &'a dyn Render<'a, T, U>) -> Self {
        self.0 = self.0.add_ref(item);
        self
    }
}

impl<'a, 'b> Render<'a, TuiOutput<'b>, Rect> for Layered<'a, TuiOutput<'b>, Rect> {
    fn render (&self, to: &'a mut TuiOutput<'b>) -> Perhaps<Rect> {
        let area = to.area;
        for layer in self.0.0.iter() {
            layer.render(to)?;
        }
        Ok(Some(area))
    }
}
