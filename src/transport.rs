mod handle;
mod jack;
mod render;
pub use self::handle::*;
pub use self::jack::*;
pub use self::render::*;
use crate::prelude::*;

pub const ACTIONS: [(&'static str, &'static str);2] = [
    ("(Shift-)Tab, Arrows ", "Navigate"),
    //("Home",                  "⏹ Stop and rewind"),
    ("(Shift-)Space",        "⏮ Play/pause"),
];

pub struct Transport {
    exited: bool
}

impl Transport {
    pub fn new () -> Result<Self, Box<dyn Error>> {
        Ok(Self { exited: false })
    }
}

impl Exitable for Transport {
    fn exit (&mut self) {
        self.exited = true
    }
    fn exited (&self) -> bool {
        self.exited
    }
}
