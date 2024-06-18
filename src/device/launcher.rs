use crate::prelude::*;

pub struct Launcher {
    name: String
}

impl Launcher {
    pub fn new (name: &str) -> Result<DynamicDevice<Self>, Box<dyn Error>> {
        Ok(DynamicDevice::new(render, handle, Self {
            name: name.into(),
        }))
    }
}

pub fn process (_: &mut Launcher, _: &Client, _: &ProcessScope) -> Control {
    Control::Continue
}

pub fn render (_: &Launcher, _: &mut Buffer, _: Rect) -> Usually<Rect> {
    Ok(Rect::default())
}

pub fn handle (_: &mut Launcher, _: &AppEvent) -> Result<(), Box<dyn Error>> {
    Ok(())
}
