use crate::*;

/// Sections in the arranger app that may be focused
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ArrangerViewFocus {
    /// The transport (toolbar) is focused
    Transport,
    /// The arrangement (grid) is focused
    Arrangement,
    /// The phrase list (pool) is focused
    PhrasePool,
    /// The phrase editor (sequencer) is focused
    PhraseEditor,
}

/// Focus layout of arranger app
impl<E: Engine> FocusGrid for ArrangerView<E> {
    type Item = ArrangerViewFocus;
    fn cursor (&self) -> (usize, usize) { self.focus_cursor }
    fn cursor_mut (&mut self) -> &mut (usize, usize) { &mut self.focus_cursor }
    fn focus_enter (&mut self) {
        let focused = self.focused();
        if !self.entered {
            self.entered = true;
            use ArrangerViewFocus::*;
            if let Some(transport) = self.transport.as_ref() {
                //transport.write().unwrap().entered = focused == Transport
            }
            self.arrangement.entered = focused == Arrangement;
            self.phrases.write().unwrap().entered = focused == PhrasePool;
            self.editor.entered = focused == PhraseEditor;
        }
    }
    fn focus_exit (&mut self) {
        if self.entered {
            self.entered = false;
            self.arrangement.entered = false;
            self.editor.entered = false;
            self.phrases.write().unwrap().entered = false;
        }
    }
    fn entered (&self) -> Option<ArrangerViewFocus> {
        if self.entered {
            Some(self.focused())
        } else {
            None
        }
    }
    fn layout (&self) -> &[&[ArrangerViewFocus]] {
        use ArrangerViewFocus::*;
        &[
            &[Transport,   Transport],
            &[Arrangement, Arrangement],
            &[PhrasePool,  PhraseEditor],
        ]
    }
    fn update_focus (&mut self) {
        use ArrangerViewFocus::*;
        let focused = self.focused();
        if let Some(transport) = self.transport.as_ref() {
            transport.write().unwrap().focused = focused == Transport
        }
        self.arrangement.focused = focused == Arrangement;
        self.phrases.write().unwrap().focused = focused == PhrasePool;
        self.editor.focused = focused == PhraseEditor;
        self.update_status();
    }
}
