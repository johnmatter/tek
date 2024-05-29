mod handle;
mod jack;
mod render;
pub use self::handle::*;
pub use self::jack::*;
pub use self::render::*;
use crate::prelude::*;

pub const ACTIONS: [(&'static str, &'static str);0] = [];

pub struct Sequencer {
    exited:   bool,
    jack:     Jack<Notifications>,
    cursor:   (u16, u16),
    duration: u16,
}

impl Sequencer {
    pub fn new () -> Result<Self, Box<dyn Error>> {
        let (client, status) = Client::new(
            "bloop-sequencer",
            ClientOptions::NO_START_SERVER
        )?;
        let jack = client.activate_async(
            Notifications,
            ClosureProcessHandler::new(Box::new(
                move |_: &Client, _: &ProcessScope| -> Control {
                    Control::Continue
                }) as Box<dyn FnMut(&Client, &ProcessScope)->Control + Send>
            )
        )?;
        Ok(Self {
            exited:   false,
            cursor:   (0, 0),
            duration: 0,
            jack,
        })
    }
}

impl Exitable for Sequencer {
    fn exit (&mut self) {
        self.exited = true
    }
    fn exited (&self) -> bool {
        self.exited
    }
}
