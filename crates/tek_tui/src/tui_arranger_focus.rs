use crate::*;

/// Sections in the arranger app that may be focused
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ArrangerFocus {
    /// The menu bar is focused
    Menu,
    /// The transport (toolbar) is focused
    Transport,
    /// The arrangement (grid) is focused
    Arranger,
    /// The phrase list (pool) is focused
    PhrasePool,
    /// The phrase editor (sequencer) is focused
    PhraseEditor,
}

impl FocusEnter for ArrangerTui {
    type Item = ArrangerFocus;
    fn focus_enter (&mut self) {
        use ArrangerFocus::*;
        let focused = self.focused();
        if !self.entered {
            self.entered = focused == Arranger;
            self.app.editor.entered  = focused == PhraseEditor;
            self.app.phrases.entered = focused == PhrasePool;
        }
    }
    fn focus_exit (&mut self) {
        if self.entered {
            self.entered = false;
            self.app.editor.entered  = false;
            self.app.phrases.entered = false;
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

/// Focus layout of arranger app
impl FocusGrid for ArrangerTui {
    type Item = ArrangerFocus;
    fn focus_cursor (&self) -> (usize, usize) {
        self.cursor
    }
    fn focus_cursor_mut (&mut self) -> &mut (usize, usize) {
        &mut self.cursor
    }
    fn focus_layout (&self) -> &[&[Self::Item]] {
        use ArrangerFocus::*;
        &[
            &[Menu,       Menu        ],
            &[Transport,  Transport   ],
            &[Arranger,   Arranger    ],
            &[PhrasePool, PhraseEditor],
        ]
    }
    fn focus_update (&mut self) {
        use ArrangerFocus::*;
        let focused = self.focused();
        if let Some(mut status_bar) = self.status_bar {
            status_bar.update(&(
                self.focused(),
                self.app.selected,
                focused == PhraseEditor && self.entered
            ))
        }
    }
}
