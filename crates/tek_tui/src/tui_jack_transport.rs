use crate::*;

impl JackApi for TransportTui {
    fn jack (&self) -> &Arc<RwLock<JackClient>> {
        &self.jack
    }
}

impl Audio for TransportTui {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        ClockAudio(self).process(client, scope)
    }
}
