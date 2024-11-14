use crate::*;

/// Sections in the sequencer app that may be focused
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum SequencerFocus {
    /// The transport (toolbar) is focused
    Transport,
    /// The phrase list (pool) is focused
    PhrasePool,
    /// The phrase editor (sequencer) is focused
    PhraseEditor,
}

impl FocusGrid for AppView<Tui, SequencerView<Tui>, SequencerViewCommand> {
    type Item = AppViewFocus<SequencerFocus>;
    fn cursor (&self) -> (usize, usize) {
        self.cursor
    }
    fn cursor_mut (&mut self) -> &mut (usize, usize) {
        &mut self.cursor
    }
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
    fn entered (&self) -> Option<Self::Item> {
        if self.entered {
            Some(self.focused())
        } else {
            None
        }
    }
    fn layout (&self) -> &[&[Self::Item]] {
        use AppViewFocus::*;
        use SequencerFocus::*;
        &[
            &[Menu,                Menu                 ],
            &[Content(Transport),  Content(Transport)   ],
            &[Content(PhrasePool), Content(PhraseEditor)],
        ]
    }
    fn update_focus (&mut self) {
        // TODO
    }
}

///// Focus layout of sequencer app
//impl<E: Engine> FocusGrid for SequencerView<E> {
    //type Item = SequencerFocus;
    //fn cursor (&self) -> (usize, usize) {
        //self.cursor
    //}
    //fn cursor_mut (&mut self) -> &mut (usize, usize) {
        //&mut self.cursor
    //}
    //fn layout (&self) -> &[&[SequencerFocus]] { &[
        //&[SequencerFocus::Transport],
        //&[SequencerFocus::PhrasePool, SequencerFocus::PhraseEditor],
    //] }
    //fn focus_enter (&mut self) {
        //self.entered = true
    //}
    //fn focus_exit (&mut self) {
        //self.entered = false
    //}
    //fn entered (&self) -> Option<Self::Item> {
        //if self.entered { Some(self.focused()) } else { None }
    //}
    //fn update_focus (&mut self) {
        //let focused = self.focused();
        //self.transport.focused = focused == SequencerFocus::Transport;
        //self.phrases.focused   = focused == SequencerFocus::PhrasePool;
        //self.editor.focused    = focused == SequencerFocus::PhraseEditor;
    //}
//}
