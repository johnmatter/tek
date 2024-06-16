use crate::prelude::*;

pub struct Plugin {
    name: String
}

impl Plugin {
    pub fn new (name: &str) -> Result<DynamicDevice<Self>, Box<dyn Error>> {
        Ok(DynamicDevice::new(render, handle, process, Self {
            name: name.into()
        }))
    }
}

pub fn process (state: &mut Plugin, client: &Client, scope: &ProcessScope) -> Control {
    Control::Continue
}

pub fn render (state: &Plugin, buf: &mut Buffer, Rect { x, y, width, height }: Rect)
    -> Usually<Rect>
{
    let style = Style::default().gray();
    draw_box(buf, Rect { x, y, width: 40, height: 8 });
    buf.set_string(x + 1, y + 1, &format!(" {}", state.name), style.white().bold());
    buf.set_string(x + 13, y + 1, &format!("│ Plugin Name"), style.not_dim());
    buf.set_string(x + 0, y + 2, &format!("├--------------------------------------┤"), style.dim());
    buf.set_string(x + 1, y + 3, &format!(" Parameter 1                      0.0"), style);
    buf.set_string(x + 1, y + 4, &format!(" Parameter 2                      0.0"), style);
    buf.set_string(x + 1, y + 5, &format!(" Parameter 3                      0.0"), style);
    buf.set_string(x + 1, y + 6, &format!(" Parameter 4                      0.0"), style);
    Ok(Rect { x, y, width: 40, height: 7 })
}

pub fn handle (state: &mut Plugin, event: &AppEvent) -> Result<(), Box<dyn Error>> {
    Ok(())
}
