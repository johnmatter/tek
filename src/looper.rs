mod handle;
mod jack;
mod render;
pub use self::handle::*;
pub use self::jack::*;
pub use self::render::*;
use crate::prelude::*;

pub struct Looper;

const ACTIONS: [(&'static str, &'static str);1] = [
    ("Ins/Del", "Add/remove loop"),
];

impl Looper {
    pub fn new () -> Result<Self, Box<dyn Error>> {
        Ok(Self)
    }
}
