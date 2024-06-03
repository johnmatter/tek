mod handle;
mod jack;
mod render;
pub use self::handle::*;
pub use self::jack::*;
pub use self::render::*;
use crate::prelude::*;

pub const ACTIONS: [(&'static str, &'static str);4] = [
    ("+/-",      "Zoom"),
    ("A/D",      "Add/delete note"),
    ("]/[",      "Duration"),
    ("CapsLock", "Auto advance"),
];

pub struct Sequencer {
    exited:    bool,
    cursor:    (u16, u16, u16),
    sequence:  Vec<Vec<Option<Event>>>,
    transport: ::jack::Transport,
    bpm:       f64,
    timesig:   (f32, f32),
}

#[derive(Clone)]
pub enum Event {
    NoteOn(u8, u8),
    NoteOff(u8)
}

impl Sequencer {
    pub fn new (client: &Client) -> Result<Self, Box<dyn Error>> {
        let transport = client.transport();
        Ok(Self {
            exited: false,
            cursor: (0, 0, 0),
            transport,
            sequence: vec![vec![None;64];4],
            bpm: 120.0,
            timesig: (4.0, 4.0)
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
