            //]))
use crate::*;

render!(|self: SequencerTui|{
    let play = PhraseSelector::play_phrase(
        &self.player,
        self.focused() == SequencerFocus::PhrasePlay,
        self.entered()
    );
    let next = PhraseSelector::next_phrase(
        &self.player,
        self.focused() == SequencerFocus::PhraseNext,
        self.entered()
    );
    Tui::to_north(
        SequencerStatusBar::from(self),
        Tui::to_south(
            TransportView::from(self),
            Tui::min_y(
                20,
                Tui::split_right(
                    20,
                    Tui::to_south(
                        Tui::fixed_y(4, play),
                        Tui::to_south(
                            Tui::fixed_y(4, next),
                            PhraseListView::from(self)
                        )
                    ),
                    PhraseView::from(self)
                )
            )
        )
    )
});

render!(|self: SequencerStatusBar|{
    let orange = Color::Rgb(255,128,0);
    let yellow = Color::Rgb(255,255,0);
    let light  = Color::Rgb(100,100,100);
    let dark   = Color::Rgb(100,100,100);
    let black  = Color::Rgb(0,0,0);
    let modeline = Tui::to_east(
        Tui::bg(
            orange,
            Tui::fg(
                black,
                Tui::bold(
                    true,
                    Tui::text(self.mode)))),
        Tui::bg(
            light,
            Tui::reduce(
                |(prefix, hotkey, suffix)|Tui::reduce(
                    Tui::to_east,
                    [
                        widget(&" "),
                        widget(*prefix),
                        widget(TuiStyle::fg(*hotkey, yellow)),
                        widget(*suffix)
                    ]
                ),
                self.help
            )
        )
    );
    let statusbar = Tui::bg(
        dark,
        Tui::reduce(
            Tui::to_east,
            [
                Tui::fg(orange, widget(&self.cpu)),
                Tui::fg(orange, widget(&self.res)),
                Tui::fg(orange, widget(&self.size)),
            ]
        )
    );
    if self.width > 60 {
        return Stack::Right(modeline, statusbar);
    }
    if self.width > 0 {
        return Stack::Down(modeline, statusbar);
    }
    return Stack::None
});
