use crate::*;
impl<E: Engine> Audio for Arranger<E> {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        if let Some(ref transport) = self.transport {
            transport.write().unwrap().process(client, scope);
        }
        todo!("arranger process")
    }
}
