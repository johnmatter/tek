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

    lay!(|add|if self.width > 60 {
        add(&row!(![
            SequencerMode::from(self),
            SequencerStats::from(self),
        ]))
    } else if self.width > 0 {
        add(&col!(![
            SequencerMode::from(self),
            SequencerStats::from(self),
        ]))
    } else {
        Ok(())
    })

});

struct SequencerMode {
    mode: &'static str,
    help: &'static [(&'static str, &'static str, &'static str)]
}
impl From<&SequencerStatusBar> for SequencerMode {
    fn from (state: &SequencerStatusBar) -> Self {
        Self {
            mode: state.mode,
            help: state.help,
        }
    }
}
render!(|self:SequencerMode|{
    let orange = Color::Rgb(255,128,0);
    let light  = Color::Rgb(100,100,100);
    let yellow = Color::Rgb(255,255,0);
    let black  = Color::Rgb(0,0,0);
    Tui::to_east(
        Tui::bg(orange, Tui::fg(black, Tui::bold(true, self.mode))),
        Tui::bg(light,  row!((prefix, hotkey, suffix) in self.help.iter() => {
            row!([" ", prefix, Tui::fg(yellow, *hotkey), suffix])
        }))
    )
});

struct SequencerStats<'a> {
    cpu:   &'a Option<String>,
    size:  &'a String,
    res:   &'a String,
}
impl<'a> From<&'a SequencerStatusBar> for SequencerStats<'a> {
    fn from (state: &'a SequencerStatusBar) -> Self {
        Self {
            cpu:  &state.cpu,
            size: &state.size,
            res:  &state.res,
        }
    }
}
render!(|self:SequencerStats<'a>|{
    let orange = Color::Rgb(255,128,0);
    let dark   = Color::Rgb(100,100,100);
    let cpu    = &self.cpu;
    let res    = &self.res;
    let size   = &self.size;
    Tui::bg(dark, row!([
        Tui::fg(orange, cpu),
        Tui::fg(orange, res),
        Tui::fg(orange, size),
    ]))
});
