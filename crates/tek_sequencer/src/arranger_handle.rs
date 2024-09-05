use crate::*;

impl Handle<Tui> for Arranger<Tui> {
    fn handle (&mut self, from: &Tui) -> Perhaps<bool> {
        if let Some(modal) = self.modal.as_mut() {
            let result = modal.handle(from)?;
            if modal.exited() {
                self.modal = None;
            }
            return Ok(result)
        }
        match from.event() {
            TuiEvent::Input(crossterm::event::Event::Key(event)) => {
                for (code, modifiers, _, _, command) in [
                    key!(Char('`'), NONE, "mode_switch", "switch the display mode", || {
                        self.mode.to_next();
                        Ok(true)
                    }),
                    key!(Up,    NONE, "cursor_up",    "move cursor up",    || {
                        match self.mode {
                            ArrangerViewMode::Horizontal => self.track_prev(),
                            _ => self.scene_prev(),
                        };
                        self.show_phrase()?;
                        Ok(true)
                    }),
                    key!(Down,  NONE, "cursor_down",  "move cursor down",  || {
                        match self.mode {
                            ArrangerViewMode::Horizontal => self.track_next(),
                            _ => self.scene_next(),
                        };
                        self.show_phrase()?;
                        Ok(true)
                    }),
                    key!(Left,  NONE, "cursor_left",  "move cursor left",  || {
                        match self.mode {
                            ArrangerViewMode::Horizontal => self.scene_prev(),
                            _ => self.track_prev(),
                        };
                        self.show_phrase()?;
                        Ok(true)
                    }),
                    key!(Right, NONE, "cursor_right", "move cursor right", || {
                        match self.mode {
                            ArrangerViewMode::Horizontal => self.scene_next(),
                            _ => self.track_next(),
                        };
                        self.show_phrase()?;
                        Ok(true)
                    }),
                    key!(Char('.'), NONE, "increment", "set next clip at cursor", || { self.phrase_next(); Ok(true) }),
                    key!(Char(','), NONE, "decrement", "set previous clip at cursor", || { self.phrase_prev(); Ok(true) }),
                    key!(Enter, NONE, "activate", "activate item at cursor", || { self.activate(); Ok(true) }),
                    key!(Char('a'), CONTROL, "scene_add", "add a new scene", || { self.scene_add(None)?; Ok(true) }),
                    key!(Char('t'), CONTROL, "track_add", "add a new track", || { self.track_add(None)?; Ok(true) }),
                    key!(Char('n'), NONE, "rename", "rename item at cursor", || { self.rename_selected(); Ok(true) }),
                    key!(Char('l'), NONE, "length", "set length of item at cursor", || { todo!(); Ok(true) }),
                    key!(Char('c'), NONE, "color", "set color of item at cursor", || { todo!(); Ok(true) })
                ].iter() {
                    if *code == event.code && modifiers.bits() == event.modifiers.bits() {
                        return command()
                    }
                }
                return Ok(None)
            },
            _ => Ok(None)
        }
    }
}
