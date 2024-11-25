use crate::*;

impl Content for SequencerTui {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        SequencerStatusBar::with(self, lay!(
            col!(
                TransportView::from(self),
                Split::right(20,
                    widget(&PhrasesView(self)),
                    widget(&PhraseView2::from(self)),
                ).min_y(20)
            ),
        ))
    }
}

impl Content for SequencerStatusBar {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        widget(&self.cpu).fg(Color::Rgb(255,128,0)).align_se().fill_x()
    }
}
