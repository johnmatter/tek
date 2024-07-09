use crate::{core::*, model::App};

pub const KEYMAP_ARRANGER: &'static [KeyBinding<App>] = keymap!(App {
    [Up,    NONE, "arranger_cursor_up",    "move cursor up",    |app: &mut App| Ok(
        match app.arranger_mode {
            false => {app.scene_cursor = app.scene_cursor.saturating_sub(1); true},
            true  => {app.track_cursor = app.track_cursor.saturating_sub(1); true},
        }
    )],
    [Down,  NONE, "arranger_cursor_down",  "move cursor down",  |app: &mut App| Ok(
        match app.arranger_mode {
            false => {app.scene_cursor = app.scenes.len().min(app.scene_cursor + 1); true},
            true  => {app.track_cursor = app.tracks.len().min(app.track_cursor + 1); true},
        }
    )],
    [Left,  NONE, "arranger_cursor_left",  "move cursor left",  |app: &mut App| Ok(
        match app.arranger_mode {
            false => {app.track_cursor = app.track_cursor.saturating_sub(1); true},
            true  => {app.scene_cursor = app.scene_cursor.saturating_sub(1); true},
        }
    )],
    [Right, NONE, "arranger_cursor_right", "move cursor right", |app: &mut App| Ok(
        match app.arranger_mode {
            false => {app.track_cursor = app.tracks.len().min(app.track_cursor + 1); true},
            true  => {app.scene_cursor = app.scenes.len().min(app.scene_cursor + 1); true},
        }
    )],
    [Enter, NONE, "arranger_activate", "activate item at cursor", |app: &mut App| Ok(
        if app.scene_cursor == 0 {
            false
        } else {
            let scene = &app.scenes[app.scene_cursor - 1];
            if app.track_cursor == 0 {
                for (i, track) in app.tracks.iter_mut().enumerate() {
                    track.sequence = scene.clips[i];
                    track.reset = true;
                }
            } else {
                let track = &mut app.tracks[app.track_cursor - 1];
                track.sequence = scene.clips[app.track_cursor - 1];
                track.reset = true;
            };
            true
        }
    )],
    [Char('.'), NONE, "arranger_increment", "set next clip at cursor", |app: &mut App| {
        //if state.cursor.0 >= 1 && state.cursor.1 >= 1 {
            //let scene_id = state.cursor.1 - 1;
            //let clip_id  = state.cursor.0 - 1;
            //let scene = &mut state.scenes[scene_id];
            //scene.clips[clip_id] = match scene.clips[clip_id] {
                //None => Some(0),
                //Some(i) => if i >= state.tracks[clip_id].sequencer.phrases.len().saturating_sub(1) {
                    //None
                //} else {
                    //Some(i + 1)
                //}
            //};
        //}
        Ok(true)
    }],
    [Char(','), NONE, "arranger_decrement", "set previous clip at cursor", |app: &mut App| {
        //if state.cursor.0 >= 1 && state.cursor.1 >= 1 {
            //let scene_id = state.cursor.1 - 1;
            //let clip_id  = state.cursor.0 - 1;
            //let scene = &mut state.scenes[scene_id];
            //scene.clips[clip_id] = match scene.clips[clip_id] {
                //None => Some(state.tracks[clip_id].sequencer.phrases.len().saturating_sub(1)),
                //Some(i) => if i == 0 {
                    //None
                //} else {
                    //Some(i - 1)
                //}
            //};
        //}
        Ok(true)
    }],
    [Char('`'), NONE, "arranger_mode_switch", "switch the display mode", |app: &mut App| {
        app.arranger_mode   = !app.seq_mode;
        Ok(true)
    }],
});
