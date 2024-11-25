use crate::*;

impl Content for SequencerTui {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        lay!(self.size, SequencerStatusBar::with(self, col!(
            TransportView::from(self),
            Split::right(20,
                col_up!(
                    PhraseSelector::play_phrase(&self.player).fixed_y(4),
                    PhraseSelector::next_phrase(&self.player).fixed_y(4),
                    PhraseListView::from(self),
                ),
                PhraseView::from(self),
            ).min_y(20)
        )))
    }
}

impl Content for SequencerStatusBar {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        row!(
            widget(&self.cpu).fg(Color::Rgb(255,128,0)),
            widget(&self.sr).fg(Color::Rgb(255,128,0)),
            widget(&self.size).fg(Color::Rgb(255,128,0)),
        ).align_se().fill_x()
    }
}
