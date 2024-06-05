use crate::prelude::*;
use super::Looper;

impl HandleInput for Looper {
    fn handle (&mut self, event: &Event) -> Result<(), Box<dyn Error>> {
        handle(self, event)
    }
}

pub fn handle (state: &mut Looper, event: &Event) -> Result<(), Box<dyn Error>> {
    Ok(())
}
