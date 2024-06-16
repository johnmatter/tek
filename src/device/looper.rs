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

pub struct Notifications;

impl NotificationHandler for Notifications {
    fn thread_init (&self, _: &Client) {
    }

    fn shutdown (&mut self, status: ClientStatus, reason: &str) {
    }

    fn freewheel (&mut self, _: &Client, is_enabled: bool) {
    }

    fn sample_rate (&mut self, _: &Client, _: Frames) -> Control {
        Control::Quit
    }

    fn client_registration (&mut self, _: &Client, name: &str, is_reg: bool) {
    }

    fn port_registration (&mut self, _: &Client, port_id: PortId, is_reg: bool) {
    }

    fn port_rename (&mut self, _: &Client, id: PortId, old: &str, new: &str) -> Control {
        Control::Continue
    }

    fn ports_connected (&mut self, _: &Client, id_a: PortId, id_b: PortId, are: bool) {
    }

    fn graph_reorder (&mut self, _: &Client) -> Control {
        Control::Continue
    }

    fn xrun (&mut self, _: &Client) -> Control {
        Control::Continue
    }
}
