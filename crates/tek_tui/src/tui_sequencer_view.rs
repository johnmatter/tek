use crate::*;

impl Content for SequencerTui {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        col!(
            widget(&TransportView(self)),
            Split::right(20,
                widget(&PhrasesView(self)),
                widget(&PhraseView(self)),
            ).min_y(20)
        )
    }
}

impl TransportViewState for SequencerTui {
    fn focus (&self) -> TransportFocus {
        self.focus
    }
    fn is_focused (&self) -> bool {
        self.focused
    }
    fn transport_state (&self) -> Option<TransportState> {
        *self.playing().read().unwrap()
    }
    fn bpm_value (&self) -> f64 {
        self.bpm().get()
    }
    fn sync_value (&self) -> f64 {
        self.sync().get()
    }
    fn format_beat (&self) -> String {
        self.current().format_beat()
    }
    fn format_msu (&self) -> String {
        self.current().usec.format_msu()
    }
}

impl PhrasesViewState for SequencerTui {
    fn focused (&self) -> bool {
        todo!() 
    }
    fn entered (&self) -> bool {
        todo!()
    }
    fn phrases (&self) -> Vec<Arc<RwLock<Phrase>>> {
        todo!()
    }
    fn phrase (&self) -> usize {
        todo!()
    }
    fn mode (&self) -> Option<&PhrasesMode> {
        &self.mode
    }
}

impl PhraseViewState for SequencerTui {
    fn focused (&self) -> bool {
        todo!()
    }
    fn entered (&self) -> bool {
        todo!()
    }
    fn keys (&self) -> &Buffer {
        todo!()
    }
    fn phrase (&self) -> &Option<Arc<RwLock<Phrase>>> {
        todo!()
    }
    fn buffer (&self) -> &BigBuffer {
        todo!()
    }
    fn note_len (&self) -> usize {
        todo!()
    }
    fn note_axis (&self) -> &RwLock<FixedAxis<usize>> {
        todo!()
    }
    fn time_axis (&self) -> &RwLock<ScaledAxis<usize>> {
        todo!()
    }
    fn size (&self) -> &Measure<Tui> {
        todo!()
    }
    fn now (&self) -> &Arc<Pulse> {
        todo!()
    }
}
