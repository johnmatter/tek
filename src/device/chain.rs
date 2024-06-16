use crate::prelude::*;

pub struct Chain {
    name:    String,
    devices: Vec<Box<dyn Device>>
}

impl Chain {
    pub fn new (name: &str, devices: Vec<Box<dyn Device>>) -> Result<DynamicDevice<Self>, Box<dyn Error>> {
        Ok(DynamicDevice::new(render, handle, process, Self {
            name: name.into(),
            devices
        }))
    }
}

pub fn process (state: &mut Chain, client: &Client, scope: &ProcessScope) -> Control {
    Control::Continue
}

pub fn render (state: &Chain, buf: &mut Buffer, area: Rect)
    -> Usually<Rect>
{
    let Rect { x, y, width, height } = area;
    let area = Rect { x, y, width: 40, height: 30 };
    let mut y = area.y;
    buf.set_string(area.x, y, "│", Style::default().black());
    buf.set_string(area.x + area.width - 1, y, "│", Style::default().black());
    buf.set_string(area.x + 2, y, "Input...", Style::default().dim());
    let mut x = 0u16;
    y = y + 1;
    for device in state.devices.iter() {
        let result = device.render(buf, Rect {
            x: area.x,
            y: area.y + y,
            width: area.width,
            height: area.height.saturating_sub(y)
        })?;
        //buf.set_string(area.x, y, format!("{y}---TOP---+{h}"), Style::default().red());
        x = x.max(result.width);
        y = y + result.height;
        y = y + 1;
        buf.set_string(area.x, y, "│", Style::default().black());
        buf.set_string(area.x + area.width - 1, y, "│", Style::default().black());
        buf.set_string(area.x + 2, y, "      Patch in ┐ │ └ Patch out", Style::default().dim());
        y = y + 1;
        //buf.set_string(area.x, y, format!("{y}---BOT---"), Style::default().red());
        //buf.set_string(area.x + area.width - 1, area.y + 1, "│", Style::default().black());
        //buf.set_string(area.x + 2, y, "Patch...", Style::default().dim());
    }
    Ok(Rect { x: area.x, y: area.y, width: x, height: y })
}

pub fn handle (state: &mut Chain, event: &AppEvent) -> Result<(), Box<dyn Error>> {
    Ok(())
}
