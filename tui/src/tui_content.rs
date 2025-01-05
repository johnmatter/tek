use crate::*;

impl Content<TuiOut> for &str {
    fn layout (&self, to: [u16;4]) -> [u16;4] {
        to.center_xy([self.chars().count() as u16, 1])
    }
    fn render (&self, to: &mut TuiOut) {
        to.blit(self, to.area.x(), to.area.y(), None)
    }
}

impl Content<TuiOut> for String {
    fn layout (&self, to: [u16;4]) -> [u16;4] {
        to.center_xy([self.chars().count() as u16, 1])
    }
    fn render (&self, to: &mut TuiOut) {
        to.blit(self, to.area.x(), to.area.y(), None)
    }
}
