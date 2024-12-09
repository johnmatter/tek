            //]))
use crate::*;

render!(|self: SequencerTui|{
    Tui::to_north(
        SequencerStatusBar::from(self),
        Tui::to_south(
            TransportView::from(self),
            Tui::min_y(
                20,
                Tui::to_east(
                    Tui::min_x(20, col!([
                        Tui::fixed_y(4, PhraseSelector::play_phrase(
                            &self.player,
                            self.focused() == SequencerFocus::PhrasePlay,
                            self.entered()
                        )),
                        Tui::fixed_y(4, PhraseSelector::next_phrase(
                            &self.player,
                            self.focused() == SequencerFocus::PhraseNext,
                            self.entered()
                        )),
                        PhraseListView::from(self)
                    ])),
                    PhraseView::from(self)
                )
            )
        )
    )
});

render!(|self: SequencerStatusBar|{

    let orange = Color::Rgb(255,128,0);

    let modeline = {
        let light  = Color::Rgb(100,100,100);
        let yellow = Color::Rgb(255,255,0);
        let black  = Color::Rgb(0,0,0);
        Tui::to_east(
            Tui::bg(orange, Tui::fg(black, Tui::bold(true, self.mode))),
            Tui::bg(light,  row!((prefix, hotkey, suffix) in self.help.iter() => {
                row!([" ", prefix, Tui::fg(yellow, *hotkey), suffix])
            }))
        )
    };

    let statusbar = {
        let dark = Color::Rgb(100,100,100);
        let cpu  = &self.cpu;
        let res  = &self.res;
        let size = &self.size;
        Tui::bg(dark, row!([
            Tui::fg(orange, cpu),
            Tui::fg(orange, res),
            Tui::fg(orange, size),
        ]))
    };

    lay!(|add|if self.width > 60 {
        add(&row!(![modeline, statusbar]))
    } else if self.width > 0 {
        add(&col!(![modeline, statusbar]))
    } else {
        Ok(())
    })

});
