use crate::prelude::*;

pub struct Plugin {
    name:   String,
    plugin: Option<::vst::host::PluginInstance>
}

impl Plugin {
    pub fn new (name: &str) -> Result<DynamicDevice<Self>, Box<dyn Error>> {
        let device = DynamicDevice::new(render, handle, process, Self {
            name: name.into(),
            plugin: None,
        });
        let mut loader = ::vst::host::PluginLoader::load(
            &std::path::Path::new("/nix/store/ij3sz7nqg5l7v2dygdvzy3w6cj62bd6r-helm-0.9.0/lib/lxvst/helm.so"),
            device.state.clone()
        )?;
        let plugin = loader.instance()?;
        device.state.lock().unwrap().plugin = Some(plugin);
        Ok(device)
    }
}

impl ::vst::host::Host for Plugin {}

pub fn process (_: &mut Plugin, _: &Client, _: &ProcessScope) -> Control {
    Control::Continue
}

pub fn render (state: &Plugin, buf: &mut Buffer, Rect { x, y, .. }: Rect)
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

pub fn handle (_: &mut Plugin, _: &AppEvent) -> Usually<bool> {
    Ok(false)
}
