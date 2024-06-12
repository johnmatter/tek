use crate::prelude::*;

pub struct Rows(pub Vec<Box<dyn Device>>);

pub struct Columns(pub Vec<Box<dyn Device>>);

impl Device for Rows {
    fn handle (&mut self, event: &EngineEvent) -> Usually<()> {
        Ok(())
    }
    fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<(u16, u16)> {
        let mut x = 0u16;
        let mut y = 0u16;
        for device in self.0.iter() {
            let (w, h) = device.render(buf, Rect {
                x: area.x,
                y: area.y + y,
                width: area.width,
                height: area.height - y
            })?;
            x = x.max(w);
            y = y + h;
        }
        Ok((x, y))
    }
}

impl Device for Columns {
    fn handle (&mut self, event: &EngineEvent) -> Result<(), Box<dyn Error>> {
        Ok(())
    }
    fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<(u16, u16)> {
        let mut x = 0u16;
        let mut y = 0u16;
        for device in self.0.iter() {
            let (w, h) = device.render(buf, Rect {
                x: area.x + x,
                y: area.y,
                width: area.width - x,
                height: area.height
            })?;
            x = x + w;
            y = y.max(h);
        }
        Ok((x, y))
    }
}
