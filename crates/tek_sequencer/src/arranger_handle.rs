use crate::*;

handle!(Arranger |self, e| {
    if let Some(modal) = self.modal.as_mut() {
        let result = modal.handle(e)?;
        if modal.exited() {
            self.modal = None;
        }
        Ok(result)
    } else {
        match e {
            AppEvent::Input(Event::Key(k)) => {
                if k.code == KeyCode::Tab {
                    self.focus_sequencer = !self.focus_sequencer;
                    Ok(true)
                } else if self.focus_sequencer {
                    if let Some(sequencer) = self.sequencer_mut() {
                        handle_keymap(sequencer, e, KEYMAP_SEQUENCER)
                    } else {
                        Ok(false)
                    }
                } else {
                    handle_keymap(self, e, KEYMAP_ARRANGER)
                }
            },
            _ => Ok(false),
        }
    }
});

/// Key bindings for arranger section.
pub const KEYMAP_ARRANGER: &'static [KeyBinding<Arranger>] = keymap!(Arranger {
    [Char('`'), NONE, "arranger_mode_switch", "switch the display mode", |arranger: &mut Arranger| {
        arranger.mode.to_next();
        Ok(true)
    }],
    [Up,    NONE, "arranger_cursor_up",    "move cursor up",    |arranger: &mut Arranger| {
        match arranger.mode {
            ArrangerViewMode::Horizontal => arranger.track_prev(),
            _ => arranger.scene_prev(),
        };
        arranger.show_phrase()?;
        Ok(true)
    }],
    [Down,  NONE, "arranger_cursor_down",  "move cursor down",  |arranger: &mut Arranger| {
        match arranger.mode {
            ArrangerViewMode::Horizontal => arranger.track_next(),
            _ => arranger.scene_next(),
        };
        arranger.show_phrase()?;
        Ok(true)
    }],
    [Left,  NONE, "arranger_cursor_left",  "move cursor left",  |arranger: &mut Arranger| {
        match arranger.mode {
            ArrangerViewMode::Horizontal => arranger.scene_prev(),
            _ => arranger.track_prev(),
        };
        arranger.show_phrase()?;
        Ok(true)
    }],
    [Right, NONE, "arranger_cursor_right", "move cursor right", |arranger: &mut Arranger| {
        match arranger.mode {
            ArrangerViewMode::Horizontal => arranger.scene_next(),
            _ => arranger.track_next(),
        };
        arranger.show_phrase()?;
        Ok(true)
    }],
    [Char('.'), NONE, "arranger_increment", "set next clip at cursor", |arranger: &mut Arranger| {
        arranger.phrase_next();
        Ok(true)
    }],
    [Char(','), NONE, "arranger_decrement", "set previous clip at cursor", |arranger: &mut Arranger| {
        arranger.phrase_prev();
        Ok(true)
    }],
    [Enter, NONE, "arranger_activate", "activate item at cursor", |arranger: &mut Arranger| {
        arranger.activate();
        Ok(true)
    }],
    [Char('a'), CONTROL, "scene_add", "add a new scene", |arranger: &mut Arranger| {
        arranger.scene_add(None)?;
        Ok(true)
    }],
    [Char('t'), CONTROL, "track_add", "add a new track", |arranger: &mut Arranger| {
        arranger.track_add(None)?;
        Ok(true)
    }],
    [Char('n'), NONE, "rename", "rename item at cursor", |arranger: &mut Arranger| {
        arranger.rename_selected();
        Ok(true)
    }],
});
