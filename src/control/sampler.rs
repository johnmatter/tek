use crate::{core::*, model::*};

pub fn handle_sampler (state: &mut Sampler, event: &AppEvent) -> Usually<bool> {
    handle_keymap(state, event, KEYMAP_SAMPLER)
}

/// Key bindings for sampler device.
pub const KEYMAP_SAMPLER: &'static [KeyBinding<Sampler>] = keymap!(Sampler {
    [Up,        NONE, "cursor_up",    "move cursor up",           cursor_up],
    [Down,      NONE, "cursor_down",  "move cursor down",         cursor_down],
    [Char('t'), NONE, "sample_play",  "play current sample",      trigger],
    [Char('a'), NONE, "sample_add",   "add a new sample",         add_sample],
    [Enter,     NONE, "sample_edit",  "edit selected sample",     edit_sample],
});

fn cursor_up (state: &mut Sampler) -> Usually<bool> {
    state.cursor.0 = if state.cursor.0 == 0 {
        state.mapped.len() - 1
    } else {
        state.cursor.0 - 1
    };
    Ok(true)
}

fn cursor_down (state: &mut Sampler) -> Usually<bool> {
    state.cursor.0 = (state.cursor.0 + 1) % state.mapped.len();
    Ok(true)
}

fn trigger (state: &mut Sampler) -> Usually<bool> {
    if let Some(sample) = state.sample() {
        state.voices.push(sample.play(0, &100.into()))
    }
    Ok(true)
}

fn add_sample (state: &mut Sampler) -> Usually<bool> {
    state.unmapped.push(Sample::new("", 0, 0, vec![]));
    Ok(true)
}

fn edit_sample (state: &mut Sampler) -> Usually<bool> {
    if let Some(sample) = state.sample() {
        state.editing = Some(sample.clone());
    }
    Ok(true)
}
