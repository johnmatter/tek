use crate::*;

impl HasFocus for SequencerTui {
    type Item = SequencerFocus;
}

impl FocusEnter for SequencerTui {
    type Item = SequencerFocus;
    fn focus_enter (&mut self) {
        let focused = self.focused();
        if !self.entered {
            self.entered = true;
            // TODO
        }
    }
    fn focus_exit (&mut self) {
        if self.entered {
            self.entered = false;
            // TODO
        }
    }
    fn focus_entered (&self) -> Option<Self::Item> {
        if self.entered {
            Some(self.focused())
        } else {
            None
        }
    }
}

impl FocusGrid for SequencerTui {
    type Item = SequencerFocus;
    fn focus_cursor (&self) -> (usize, usize) {
        self.cursor
    }
    fn focus_cursor_mut (&mut self) -> &mut (usize, usize) {
        &mut self.cursor
    }
    fn focus_layout (&self) -> &[&[Self::Item]] {
        use SequencerFocus::*;
        &[
            &[Menu,       Menu        ],
            &[Transport,  Transport   ],
            &[PhrasePool, PhraseEditor],
        ]
    }
    fn focus_update (&mut self) {
        // TODO
    }
}
