use crate::{core::*, model::*};

pub fn handle (state: &mut Sampler, event: &AppEvent) -> Usually<bool> {
    handle_keymap(state, event, KEYMAP)
}

pub const KEYMAP: &'static [KeyBinding<Sampler>] = keymap!(Sampler {
    [Up,        NONE, "cursor_up",   "move cursor up",           cursor_up],
    [Down,      NONE, "cursor_down", "move cursor down",         cursor_down],
    [Char('t'), NONE, "trigger",     "play current sample",      trigger],
    [Enter,     NONE, "select",      "select item under cursor", select],
});

fn cursor_up (state: &mut Sampler) -> Usually<bool> {
    state.cursor.0 = if state.cursor.0 == 0 {
        state.samples.len() - 1
    } else {
        state.cursor.0 - 1
    };
    Ok(true)
}

fn cursor_down (state: &mut Sampler) -> Usually<bool> {
    state.cursor.0 = (state.cursor.0 + 1) % state.samples.len();
    Ok(true)
}

fn trigger (state: &mut Sampler) -> Usually<bool> {
    for (i, sample) in state.samples.values().enumerate() {
        if i == state.cursor.0 {
            state.voices.push(sample.play(0, &100.into()))
        }
    }
    Ok(true)
}

fn select (state: &mut Sampler) -> Usually<bool> {
    for (i, _sample) in state.samples.values().enumerate() {
        if i == state.cursor.0 {
            //state.voices.push(sample.play(0))
        }
    }
    Ok(true)
}
