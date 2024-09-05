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
            TuiEvent::Input(key) => match key {
                // mode_switch: switch the display mode
                key!(KeyCode::Char('`')) => {
                    self.mode.to_next();
                    Ok(Some(true))
                },
                // cursor_up: move cursor up
                key!(KeyCode::Up) => {
                    match self.mode {
                        ArrangerViewMode::Horizontal => self.track_prev(),
                        _ => self.scene_prev(),
                    };
                    self.show_phrase()?;
                    Ok(Some(true))
                },
                // cursor_down
                key!(KeyCode::Down) => {
                    match self.mode {
                        ArrangerViewMode::Horizontal => self.track_next(),
                        _ => self.scene_next(),
                    };
                    self.show_phrase()?;
                    Ok(Some(true))
                },
                // cursor left
                key!(KeyCode::Left) => {
                    match self.mode {
                        ArrangerViewMode::Horizontal => self.scene_prev(),
                        _ => self.track_prev(),
                    };
                    self.show_phrase()?;
                    Ok(Some(true))
                },
                // cursor right
                key!(KeyCode::Right) => {
                    match self.mode {
                        ArrangerViewMode::Horizontal => self.scene_next(),
                        _ => self.track_next(),
                    };
                    self.show_phrase()?;
                    Ok(Some(true))
                },
                // increment: use next clip here
                key!(KeyCode::Char('.')) => {
                    self.phrase_next();
                    Ok(Some(true))
                },
                // increment: use next clip here
                key!(KeyCode::Char(',')) => {
                    self.phrase_prev();
                    Ok(Some(true)) 
                },
                // decrement: use previous clip here
                key!(KeyCode::Enter) => {
                    self.activate();
                    Ok(Some(true))
                },
                // scene_add: add a new scene
                key!(Ctrl-KeyCode::Char('a')) => {
                    self.scene_add(None)?;
                    Ok(Some(true))
                },
                // track_add: add a new scene
                key!(Ctrl-KeyCode::Char('t')) => {
                    self.track_add(None)?;
                    Ok(Some(true))
                },
                // rename: add a new scene
                key!(KeyCode::Char('n')) => {
                    self.rename_selected();
                    Ok(Some(true))
                },
                // length: add a new scene
                key!(KeyCode::Char('l')) => {
                    todo!();
                    Ok(Some(true))
                },
                // color: set color of item at cursor
                key!(KeyCode::Char('c')) => {
                    todo!();
                    Ok(Some(true))
                },
                _ => Ok(None)
            },
            _ => Ok(None)
        }
    }
}
