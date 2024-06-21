use crate::prelude::*;

pub struct Launcher {
    name: String
}

impl Launcher {
    pub fn new (name: &str) -> Result<DynamicDevice<Self>, Box<dyn Error>> {
        Ok(DynamicDevice::new(render, handle, process, Self {
            name: name.into(),
        }))
    }
}

pub fn process (_: &mut Launcher, _: &Client, _: &ProcessScope) -> Control {
    Control::Continue
}

pub fn render (_: &Launcher, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
    for i in 1..=8 {
        buf.set_string(area.x + 2 + (i-1) * 10, area.y, format!("Track#{i} | "), Style::default())
    }
    for i in 0..=7 {
        for j in 0..=7 {
            buf.set_string(area.x + 2 + i * 10, area.y + 2 + j, format!("······· | "), Style::default().dim())
        }
    }
    Ok(draw_box(buf, Rect {
        x: area.x,
        y: area.y - 1,
        width: area.width,
        height: 12
    }))
}

pub fn handle (_: &mut Launcher, _: &AppEvent) -> Usually<bool> {
    Ok(false)
}
