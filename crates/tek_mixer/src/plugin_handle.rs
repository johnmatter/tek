use crate::*;

impl Handle<Tui> for Plugin<Tui> {
    fn handle (&mut self, from: &Tui) -> Perhaps<bool> {
        handle_keymap(self, &from.event(), KEYMAP_PLUGIN).map(|x|Some(x))
    }
}

/// Key bindings for plugin device.
pub const KEYMAP_PLUGIN: &'static [KeyBinding<Plugin>] = keymap!(Plugin {
    [Up,        NONE, "/plugin/cursor_up",   "move cursor up",   |s: &mut Plugin|{
        s.selected = s.selected.saturating_sub(1);
        Ok(true)
    }],
    [Down,      NONE, "/plugin/cursor_down", "move cursor down", |s: &mut Plugin|{
        s.selected = (s.selected + 1).min(match &s.plugin {
            Some(PluginKind::LV2(LV2Plugin { port_list, .. })) => port_list.len() - 1,
            _ => unimplemented!()
        });
        Ok(true)
    }],
    [PageUp,    NONE, "/plugin/cursor_page_up",   "move cursor up",   |s: &mut Plugin|{
        s.selected = s.selected.saturating_sub(8);
        Ok(true)
    }],
    [PageDown,  NONE, "/plugin/cursor_page_down", "move cursor down", |s: &mut Plugin|{
        s.selected = (s.selected + 10).min(match &s.plugin {
            Some(PluginKind::LV2(LV2Plugin { port_list, .. })) => port_list.len() - 1,
            _ => unimplemented!()
        });
        Ok(true)
    }],
    [Char(','), NONE, "/plugin/decrement",   "decrement value",  |s: &mut Plugin|{
        match s.plugin.as_mut() {
            Some(PluginKind::LV2(LV2Plugin { port_list, ref mut instance, .. })) => {
                let index = port_list[s.selected].index;
                if let Some(value) = instance.control_input(index) {
                    instance.set_control_input(index, value - 0.01);
                }
            },
            _ => {}
        }
        Ok(true)
    }],
    [Char('.'), NONE, "/plugin/decrement",   "increment value",  |s: &mut Plugin|{
        match s.plugin.as_mut() {
            Some(PluginKind::LV2(LV2Plugin { port_list, ref mut instance, .. })) => {
                let index = port_list[s.selected].index;
                if let Some(value) = instance.control_input(index) {
                    instance.set_control_input(index, value + 0.01);
                }
            },
            _ => {}
        }
        Ok(true)
    }],
    [Char('g'), NONE, "/plugin/gui_toggle", "toggle plugin UI", |s: &mut Plugin|{
        match s.plugin {
            Some(PluginKind::LV2(ref mut plugin)) => {
                plugin.ui_thread = Some(run_lv2_ui(LV2PluginUI::new()?)?);
            },
            Some(_) => unreachable!(),
            None => {}
        }
        Ok(true)
    }],
});
