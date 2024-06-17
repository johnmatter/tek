use crate::prelude::*;

pub struct Looper {
    name: String
}

impl Looper {
    pub fn new (name: &str) -> Result<DynamicDevice<Self>, Box<dyn Error>> {
        Ok(DynamicDevice::new(render, handle, process, Self {
            name: name.into(),
        }))
    }
}

pub fn process (
    state:  &mut Looper,
    client: &Client,
    scope:  &ProcessScope
) -> Control {
    Control::Continue
}

pub fn render (state: &Looper, buf: &mut Buffer, area: Rect)
    -> Usually<Rect>
{
    //let move_to = |col, row| MoveTo(offset.0 + col, offset.1 + row);
    //stdout
        //.queue(move_to(0,  0))?.queue(Print(" Name       Input   Length     Route"))?
        //.queue(move_to(0,  1))?.queue(PrintStyledContent(" Metronome  [ ]     ████       Track 1".bold()))?
        //.queue(move_to(0,  2))?.queue(PrintStyledContent(" Loop 1     [ ]     ████       Track 1".bold()))?
        //.queue(move_to(0,  3))?.queue(PrintStyledContent(" Loop 2     [ ]     ████████   Track 2".bold()))?
        //.queue(move_to(0,  4))?.queue(PrintStyledContent(" Loop 3     [ ]     ████████   Track 3".bold()))?;
    Ok(Rect::default())
}

pub fn handle (state: &mut Looper, event: &AppEvent) -> Result<(), Box<dyn Error>> {
    Ok(())
}

pub const ACTIONS: [(&'static str, &'static str);1] = [
    ("Ins/Del", "Add/remove loop"),
];
