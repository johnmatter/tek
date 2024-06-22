use crate::prelude::*;

pub trait Ports {
    fn audio_ins  (&self) -> Usually<Vec<String>>;
    fn audio_outs (&self) -> Usually<Vec<String>>;
    fn midi_ins   (&self) -> Usually<Vec<String>>;
    fn midi_outs  (&self) -> Usually<Vec<String>>;
    fn connect (&mut self, connect: bool, source: &str, target: &str);
    fn connect_all (&mut self, connections: &[(bool, &str, &str)]) {
        for (connect, source, target) in connections.iter() {
            self.connect(*connect, source, target)
        }
    }
}
