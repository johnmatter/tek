use crate::{core::*, model::*};

pub fn handle (state: &mut Plugin, event: &AppEvent) -> Usually<bool> {
    handle_keymap(state, event, KEYMAP)
}

pub const KEYMAP: &'static [KeyBinding<Plugin>] = keymap!(Plugin {
    [Up,        NONE, "cursor_up",   "move cursor up",   cursor_up],
    [Down,      NONE, "cursor_down", "move cursor down", cursor_down],
    [Char(','), NONE, "decrement",   "decrement value",  decrement],
    [Char('.'), NONE, "increment",   "increment value",  increment],
});

fn cursor_up (s: &mut Plugin) -> Usually<bool> {
    if s.selected > 0 {
        s.selected = s.selected - 1
    } else {
        s.selected = match &s.plugin {
            Some(PluginKind::LV2(LV2Plugin { port_list, .. })) => port_list.len() - 1,
            _ => 0
        }
    }
    Ok(true)
}

fn cursor_down (s: &mut Plugin) -> Usually<bool> {
    s.selected = s.selected + 1;
    match &s.plugin {
        Some(PluginKind::LV2(LV2Plugin { port_list, .. })) => {
            if s.selected >= port_list.len() {
                s.selected = 0;
            }
        },
        _ => {}
    }
    Ok(true)
}

fn decrement (s: &mut Plugin) -> Usually<bool> {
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
}

fn increment (s: &mut Plugin) -> Usually<bool> {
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
}
