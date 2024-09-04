use crate::*;

impl <T, U> Handle for Track<T, U> {
    fn handle (&mut self, event: &AppEvent) -> Usually<bool> {
        match event {
            AppEvent::Input(crossterm::event::Event::Key(event)) => {
                for (code, modifiers, _, _, command) in [
                    key!(Up,    NONE, "chain_cursor_up",   "move cursor up", || {
                        Ok(true)
                    }),
                    key!(Down,  NONE, "chain_cursor_down", "move cursor down", || {
                        Ok(true)
                    }),
                    key!(Left,  NONE, "chain_cursor_left", "move cursor left", || {
                        //if let Some(track) = app.arranger.track_mut() {
                            //track.device = track.device.saturating_sub(1);
                            //return Ok(true)
                        //}
                        Ok(false)
                    }),
                    key!(Right, NONE, "chain_cursor_right", "move cursor right", || {
                        //if let Some(track) = app.arranger.track_mut() {
                            //track.device = (track.device + 1).min(track.devices.len().saturating_sub(1));
                            //return Ok(true)
                        //}
                        Ok(false)
                    }),
                    key!(Char('`'), NONE, "chain_mode_switch", "switch the display mode", || {
                        //app.chain_mode = !app.chain_mode;
                        Ok(true)
                    }),
                ].iter() {
                    if *code == event.code && modifiers.bits() == event.modifiers.bits() {
                        return command()
                    }
                }
                return Ok(false)
            },
            _ => Ok(false)
        }
    }
}
