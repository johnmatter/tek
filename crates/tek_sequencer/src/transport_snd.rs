use crate::*;
impl<E: Engine> Audio for TransportToolbar<E> {
    fn process (&mut self, _: &Client, scope: &ProcessScope) -> Control {
        self.update(&scope);
        Control::Continue
    }
}
