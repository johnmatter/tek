use crate::*;
/// Handle top-level events in standalone sequencer.
impl Handle<Tui> for Sequencer<Tui> {
    fn handle (&mut self, from: &TuiInput) -> Perhaps<bool> {
        if !match self.focused() {
            SequencerFocus::Transport    => self.transport.handle(from)?,
            SequencerFocus::PhrasePool   => self.phrases.handle(from)?,
            SequencerFocus::PhraseEditor => self.editor.handle(from)?
        }.unwrap_or(false) {
            match from.event() {
                // Tab navigation
                key!(KeyCode::Tab)           => { self.focus_next();  },
                key!(Shift-KeyCode::Tab)     => { self.focus_prev();  },
                key!(KeyCode::BackTab)       => { self.focus_prev();  },
                key!(Shift-KeyCode::BackTab) => { self.focus_prev();  },
                // Directional navigation
                key!(KeyCode::Up)            => { self.focus_up();    },
                key!(KeyCode::Down)          => { self.focus_down();  },
                key!(KeyCode::Left)          => { self.focus_left();  },
                key!(KeyCode::Right)         => { self.focus_right(); },
                // Global play/pause binding
                key!(KeyCode::Char(' ')) => match self.transport {
                    Some(ref mut transport) => { transport.write().unwrap().toggle_play()?; },
                    None => { return Ok(None) }
                },
                _ => {}
            }
        };
        Ok(Some(true))
    }
}
impl Handle<Tui> for PhrasePool<Tui> {
    fn handle (&mut self, from: &TuiInput) -> Perhaps<bool> {
        match self.mode {
            Some(PhrasePoolMode::Rename(phrase, ref mut old_name)) => {
                let mut phrase = self.phrases[phrase].write().unwrap();
                match from.event() {
                    key!(KeyCode::Backspace)     => { phrase.name.pop(); },
                    key!(KeyCode::Char(c))       => { phrase.name.push(*c); },
                    key!(Shift-KeyCode::Char(c)) => { phrase.name.push(*c); },
                    key!(KeyCode::Esc)   => { phrase.name = old_name.clone(); self.mode = None; },
                    key!(KeyCode::Enter) => { self.mode = None; },
                    _ => return Ok(Some(true))
                }
            },
            Some(PhrasePoolMode::Length(phrase, ref mut length, ref mut focus)) => {
                match from.event() {
                    key!(KeyCode::Left)  => { focus.prev() },
                    key!(KeyCode::Right) => { focus.next() },
                    key!(KeyCode::Esc)   => { self.mode = None; },
                    key!(KeyCode::Enter) => {
                        self.phrases[phrase].write().unwrap().length = *length;
                        self.mode = None;
                    },
                    key!(KeyCode::Up)    => match focus {
                        PhraseLengthFocus::Bar  => { *length += 4 * PPQ },
                        PhraseLengthFocus::Beat => { *length += PPQ },
                        PhraseLengthFocus::Tick => { *length += 1 },
                    },
                    key!(KeyCode::Down)  => match focus {
                        PhraseLengthFocus::Bar  => { *length = length.saturating_sub(4 * PPQ) },
                        PhraseLengthFocus::Beat => { *length = length.saturating_sub(PPQ) },
                        PhraseLengthFocus::Tick => { *length = length.saturating_sub(1) },
                    },
                    _ => return Ok(Some(true))
                }
            },
            None => match from.event() {
                key!(KeyCode::Up)        => { self.select_prev() },
                key!(KeyCode::Down)      => { self.select_next() },
                key!(KeyCode::Delete)    => { self.delete_selected() },
                key!(KeyCode::Char('a')) => { self.append_new(None, None) },
                key!(KeyCode::Char('i')) => { self.insert_new(None, None) },
                key!(KeyCode::Char('d')) => { self.insert_dup() },
                key!(KeyCode::Char('c')) => { self.randomize_color() },
                key!(KeyCode::Char('n')) => { self.begin_rename() },
                key!(KeyCode::Char('t')) => { self.begin_length() },
                key!(KeyCode::Char(',')) => { self.move_up() },
                key!(KeyCode::Char('.')) => { self.move_down() },
                _ => return Ok(None),
            }
        }

        return Ok(Some(true))
    }
}
impl Handle<Tui> for PhraseEditor<Tui> {
    fn handle (&mut self, from: &TuiInput) -> Perhaps<bool> {
        match from.event() {
            key!(KeyCode::Char('`')) => { self.mode = !self.mode; },
            key!(KeyCode::Enter)     => { self.entered = true;    },
            key!(KeyCode::Esc)       => { self.entered = false;   },
            key!(KeyCode::PageUp)    => {
                let mut axis = self.note_axis.write().unwrap();
                axis.start_dec(3);
                axis.point_dec(3);
            },
            key!(KeyCode::PageDown)  => {
                let mut axis = self.note_axis.write().unwrap();
                axis.start_inc(3);
                axis.point_inc(3);
            },
            key!(KeyCode::Up) => match self.entered {
                true  => {
                    let mut axis = self.note_axis.write().unwrap();
                    axis.point_dec(1);
                    if let Some(point) = axis.point {
                        if point < axis.start {
                            axis.start = point;
                        }
                    }
                },
                false => { self.note_axis.write().unwrap().start_dec(1); },
            },
            key!(KeyCode::Down) => match self.entered {
                true  => {
                    let mut axis = self.note_axis.write().unwrap();
                    axis.point_inc(1);
                    if let Some(point) = axis.point {
                        if point > 73 {
                            axis.point = Some(73);
                        }
                    }
                },
                false => { self.note_axis.write().unwrap().start_inc(1); },
            },
            key!(KeyCode::Left) => {
                let scale = self.time_axis.read().unwrap().scale;
                match self.entered {
                    true  => { self.time_axis.write().unwrap().point_dec(scale); },
                    false => { self.time_axis.write().unwrap().start_dec(scale); },
                };
            },
            key!(KeyCode::Right) => {
                let scale = self.time_axis.read().unwrap().scale;
                match self.entered {
                    true  => { self.time_axis.write().unwrap().point_inc(scale); },
                    false => { self.time_axis.write().unwrap().start_inc(scale); },
                }
            },
            key!(KeyCode::Char('-')) => {
                let scale = self.time_axis.read().unwrap().scale;
                self.time_axis.write().unwrap().scale = next_note_length(scale)
            },
            key!(KeyCode::Char('_')) => {
                let scale = self.time_axis.read().unwrap().scale;
                self.time_axis.write().unwrap().scale = next_note_length(scale)
            },
            key!(KeyCode::Char('=')) => {
                let scale = self.time_axis.read().unwrap().scale;
                self.time_axis.write().unwrap().scale = prev_note_length(scale)
            },
            key!(KeyCode::Char('+')) => {
                let scale = self.time_axis.read().unwrap().scale;
                self.time_axis.write().unwrap().scale = prev_note_length(scale)
            },
            key!(KeyCode::Char('[')) => if self.entered {
                self.note_len = prev_note_length(self.note_len)
            },
            key!(KeyCode::Char(']')) => if self.entered {
                self.note_len = next_note_length(self.note_len)
            },
            key!(KeyCode::Char('a')) => if self.entered {
                self.put();
                let point   = self.time_axis.read().unwrap().point;
                let length  = self.phrase.as_ref().map(|p|p.read().unwrap().length).unwrap_or(1);
                let forward = |time|(time + self.note_len) % length;
                self.time_axis.write().unwrap().point = point.map(forward);
            },
            key!(KeyCode::Char('s')) => if self.entered {
                self.put();
            },

            _ => { return Ok(None) }
        }
        return Ok(Some(true))
    }
}
