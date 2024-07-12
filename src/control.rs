use crate::{core::*, handle, App, AppSection};

pubmod!{ arranger chain mixer plugin sampler sequencer }

handle!{
    App |self, e| {
        if let Some(ref mut modal) = self.modal {
            if modal.handle(e)? {
                self.modal = None;
                return Ok(true)
            };
        }
        Ok(if self.entered {
            handle_focused(self, e)?
                || handle_keymap(self, e, KEYMAP)?
                || handle_keymap(self, e, KEYMAP_FOCUS)?
        } else {
            handle_keymap(self, e, KEYMAP)?
                || handle_keymap(self, e, KEYMAP_FOCUS)?
                || handle_focused(self, e)?
        })
    }
}

fn handle_focused (state: &mut App, e: &AppEvent) -> Usually<bool> {
    match state.section {
        AppSection::Transport =>
            Ok(false),
        AppSection::Arranger =>
            handle_keymap(state, e, crate::control::arranger::KEYMAP_ARRANGER),
        AppSection::Sequencer =>
            handle_keymap(state, e, crate::control::sequencer::KEYMAP_SEQUENCER),
        AppSection::Chain => Ok(if state.entered {
            handle_device(state, e)? || handle_keymap(state, e, crate::control::chain::KEYMAP_CHAIN)?
        } else {
            handle_keymap(state, e, crate::control::chain::KEYMAP_CHAIN)? || handle_device(state, e)?
        })
    }
}

fn handle_device (state: &mut App, e: &AppEvent) -> Usually<bool> {
    state.track_mut()
        .and_then(|(_, track)|track.device_mut())
        .map(|mut device|device.handle(e))
        .transpose()
        .map(|x|x.unwrap_or(false))
}

pub const KEYMAP_FOCUS: &'static [KeyBinding<App>] = keymap!(App {
    [Char(';'), NONE, "command", "open command palette", |app: &mut App| {
        app.modal = Some(Box::new(crate::view::HelpModal::new()));
        Ok(true)
    }],
    [Tab, NONE,  "focus_next", "focus next area",     focus_next],
    [Tab, SHIFT, "focus_prev", "focus previous area", focus_prev],
    [Esc, NONE,  "focus_exit", "unfocus", |app: &mut App|{
        app.entered = false;
        Ok(true)
    }],
    [Enter, NONE, "focus_enter", "activate item at cursor", |app: &mut App|{
        app.entered = true;
        Ok(true)
    }],
});

pub const KEYMAP: &'static [KeyBinding<App>] = keymap!(App {
    //[F(1), NONE, "help_toggle", "toggle help", |_: &mut App| {Ok(true)}],

    [Up,   NONE, "focus_prev", "focus previous area", |app: &mut App|match app.track_cursor {
        0 => {app.section = AppSection::Arranger;Ok(true)},
        _ => focus_prev(app)
    }],
    [Down, NONE, "focus_next", "focus next area",     |app: &mut App|match app.track_cursor {
        0 => {app.section = AppSection::Chain;Ok(true)},
        _ => focus_next(app)
    }],

    [Char(' '), NONE, "play_toggle",    "play or pause",    |app: &mut App| {
        app.transport.toggle_play()?;
        Ok(true)
    }],
    [Char('r'), NONE, "record_toggle",  "toggle recording", |app: &mut App| {
        app.track_mut().map(|t|t.1.toggle_record());
        Ok(true)
    }],
    [Char('o'), NONE, "overdub_toggle", "toggle overdub",   |app: &mut App| {
        app.track_mut().map(|t|t.1.toggle_overdub());
        Ok(true)
    }],
    [Char('m'), NONE, "monitor_toggle", "toggle monitor",   |app: &mut App| {
        app.track_mut().map(|t|t.1.toggle_monitor());
        Ok(true)
    }],

    [Char('+'), NONE, "quant_inc", "quantize coarser", |app: &mut App| {
        app.transport.quant = next_note_length(app.transport.quant);
        Ok(true)
    }],
    [Char('_'), NONE, "quant_dec", "quantize finer",   |app: &mut App| {
        app.transport.quant = prev_note_length(app.transport.quant);
        Ok(true)
    }],

    [Char('='), NONE, "zoom_in",  "show fewer ticks per block",  |app: &mut App| {
        app.seq_buf.time_zoom = prev_note_length(app.seq_buf.time_zoom);
        Ok(true)
    }],
    [Char('-'), NONE, "zoom_out", "show more ticks per block", |app: &mut App| {
        app.seq_buf.time_zoom = next_note_length(app.seq_buf.time_zoom);
        Ok(true)
    }],

    [Char('x'), NONE, "extend", "double the current clip",   |app: &mut App| {
        if let Some(phrase) = app.phrase_mut() {
            let mut notes = phrase.notes.clone();
            notes.extend_from_slice(&mut phrase.notes);
            phrase.notes = notes;
            phrase.length = phrase.length * 2;
        }
        Ok(true)
    }],

    [Char('l'), NONE, "loop_toggle",       "toggle looping",            |_app: &mut App| {
        // TODO: This toggles the loop flag for the clip under the cursor.
        Ok(true)
    }],
    [Char('['), NONE, "loop_start_dec",    "move loop start back",      |_app: &mut App| {
        // TODO: This moves the loop start to the previous quant.
        Ok(true)
    }],
    [Char(']'), NONE, "loop_start_inc",    "move loop start forward",   |_app: &mut App| {
        // TODO: This moves the loop start to the next quant.
        Ok(true)
    }],
    [Char('{'), NONE, "loop_end_dec",      "move loop end back",        |_app: &mut App| {
        // TODOO: This moves the loop end to the previous quant.
        Ok(true)
    }],
    [Char('}'), NONE, "loop_end_inc",      "move loop end forward",     |_app: &mut App| {
        // TODO: This moves the loop end to the next quant.
        Ok(true)
    }],


    [Char('a'), CONTROL, "scene_add",      "add a new scene",           |app: &mut App| {
        app.add_scene(None)?;
        Ok(true)
    }],
    [Char('t'), CONTROL, "track_add",      "add a new track",           |app: &mut App| {
        app.add_track(None)?;
        Ok(true)
    }],

    [Char('.'), NONE,    "cursor_inc",       "increment value",          increment],
    [Char(','), NONE,    "cursor_dec",       "decrement value",          decrement],
    [Delete,    CONTROL, "cursor_delete",    "delete item at cursor",    delete],
    [Char('d'), CONTROL, "cursor_duplicate", "duplicate scene or track", duplicate],

    //[Char('r'), CONTROL, "rename",         "rename current element",    rename],
//    [Char('s'), NONE,  "stop_and_rewind", "Stop and rewind",          stop_and_rewind],
});

fn focus_next (app: &mut App) -> Usually<bool> {
    app.section.next();
    Ok(true)
}

fn focus_prev (app: &mut App) -> Usually<bool> {
    app.section.prev();
    Ok(true)
}

fn increment (_: &mut App) -> Usually<bool> {
    Ok(false)
}


fn decrement (_: &mut App) -> Usually<bool> {
    Ok(false)
}

fn delete (app: &mut App) -> Usually<bool> {
    match app.section {
        AppSection::Arranger => delete_track(app),
        _ => Ok(false)
    }
}

fn delete_track (app: &mut App) -> Usually<bool> {
    if app.tracks.len() > 0 {
        let track = app.tracks.remove(app.track_cursor);
        app.track_cursor = app.track_cursor.saturating_sub(1);
        track.midi_out.map(|port|app.client().unregister_port(port)).transpose()?;
        return Ok(true)
    }
    Ok(false)
}

fn duplicate (_: &mut App) -> Usually<bool> { Ok(true) }
