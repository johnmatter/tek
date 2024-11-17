use crate::*;

impl Content for SequencerTui {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        col!(
            widget(&TransportRefView(self)),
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
    fn focused (&self) -> bool {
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

impl PhrasesViewState for ArrangerTui {
}

impl PhraseViewState for ArrangerTui {
}
