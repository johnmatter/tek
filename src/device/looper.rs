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

pub fn process (_: &mut Looper, _: &Client, _: &ProcessScope) -> Control {
    Control::Continue
}

pub fn render (_: &Looper, _: &mut Buffer, _: Rect) -> Usually<Rect> {
    Ok(Rect::default())
}

pub fn handle (_: &mut Looper, _: &AppEvent) -> Result<(), Box<dyn Error>> {
    Ok(())
}

pub const ACTIONS: [(&'static str, &'static str);1] = [
    ("Ins/Del", "Add/remove loop"),
];
