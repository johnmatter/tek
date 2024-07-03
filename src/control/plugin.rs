use crate::{core::*, model::*};

pub fn handle (s: &mut Plugin, event: &AppEvent) -> Usually<bool> {
    handle_keymap(s, event, keymap!(Plugin {

        [Up,   NONE, "cursor_up",   "move cursor up",
            |s: &mut Plugin|{
                if s.selected > 0 {
                    s.selected = s.selected - 1
                } else {
                    s.selected = match &s.plugin {
                        Some(PluginKind::LV2(LV2Plugin { port_list, .. })) => port_list.len() - 1,
                        _ => 0
                    }
                }
                Ok(true)
            }],

        [Down, NONE, "cursor_down", "move cursor down",
            |s: &mut Plugin|{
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
            }],

        [Char(','), NONE, "decrement", "decrement value",
            |s: &mut Plugin|{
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

        [Char('.'), NONE, "increment", "increment value",
            |s: &mut Plugin|{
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

        [Char('m'), NONE, "toggle_midi_map", "toggle midi map mode",
            |s: &mut Plugin|{
                s.mapping = !s.mapping;
                Ok(true)
            }]

    }))
}

