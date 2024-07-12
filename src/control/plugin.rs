use crate::{core::*, model::*};

pub fn handle_plugin (state: &mut Plugin, event: &AppEvent) -> Usually<bool> {
    handle_keymap(state, event, KEYMAP_PLUGIN)
}

/// Key bindings for plugin device.
pub const KEYMAP_PLUGIN: &'static [KeyBinding<Plugin>] = keymap!(Plugin {
    [Up,        NONE, "cursor_up",   "move cursor up",   |s: &mut Plugin|{
        s.selected = s.selected.saturating_sub(1);
        Ok(true)
    }],
    [Down,      NONE, "cursor_down", "move cursor down", |s: &mut Plugin|{
        s.selected = (s.selected + 1).min(match &s.plugin {
            Some(PluginKind::LV2(LV2Plugin { port_list, .. })) => port_list.len() - 1,
            _ => unimplemented!()
        });
        Ok(true)
    }],
    [PageUp,    NONE, "cursor_up",   "move cursor up",   |s: &mut Plugin|{
        s.selected = s.selected.saturating_sub(8);
        Ok(true)
    }],
    [PageDown,  NONE, "cursor_down", "move cursor down", |s: &mut Plugin|{
        s.selected = (s.selected + 10).min(match &s.plugin {
            Some(PluginKind::LV2(LV2Plugin { port_list, .. })) => port_list.len() - 1,
            _ => unimplemented!()
        });
        Ok(true)
    }],
    [Char(','), NONE, "decrement",   "decrement value",  |s: &mut Plugin|{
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
    [Char('.'), NONE, "increment",   "increment value",  |s: &mut Plugin|{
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
});
