use crate::*;

pub struct PhraseSelector {
    pub(crate) title:   &'static str,
    pub(crate) phrase:  Option<(Moment, Option<Arc<RwLock<Phrase>>>)>,
    pub(crate) time:    String,
}

// TODO: Display phrases always in order of appearance
render!(|self: PhraseSelector|{
    let Self { title, phrase, time } = self;
    let border_bg    = TuiTheme::border_bg();
    let border_color = TuiTheme::bo1();
    let border       = Lozenge(Style::default().bg(border_bg).fg(border_color));
    let title_color  = TuiTheme::g(200);
    Tui::fixed_y(2, lay!(move|add|{
        //if phrase.is_none() {
            //add(&Tui::fill_x(border))?;
        //}
        add(&Tui::push_x(1, Tui::fg(title_color, *title)))?;
        if let Some((_started, Some(phrase))) = phrase {
            let Phrase { ref name, color, .. } = *phrase.read().unwrap();
            add(&Tui::bg(color.base.rgb, Tui::fill_x(col!([
                Tui::fill_x(lay!([
                    Tui::fill_x(Tui::at_w(Tui::fg(TuiTheme::g(255), format!(" ")))),
                    Tui::inset_x(1, Tui::fill_x(Tui::at_e(Tui::fg(TuiTheme::g(255), time))))
                ])),
                Tui::bold(true, Tui::fg(TuiTheme::g(255), format!(" {name}")))
            ]))))?;
        }
        Ok(())
    }))
});
impl PhraseSelector {
    // beats elapsed
    pub fn play_phrase <T: HasPlayPhrase + HasClock> (state: &T) -> Self {
        let phrase = state.play_phrase().clone();
        Self {
            title: "Now:",
            time: if let Some(elapsed) = state.pulses_since_start_looped() {
                format!("+{:>}", state.clock().timebase.format_beats_0(elapsed))
            } else {
                String::from("")
            },
            phrase,
        }
    }
    // beats until switchover
    pub fn next_phrase <T: HasPlayPhrase> (state: &T) -> Self {
        let phrase = state.next_phrase().clone();
        Self {
            title: "Next:",
            time: phrase.as_ref().map(|(t, _)|{
                let target  = t.pulse.get();
                let current = state.clock().playhead.pulse.get();
                if target > current {
                    let remaining = target - current;
                    format!("-{:>}", state.clock().timebase.format_beats_0(remaining))
                } else {
                    String::new()
                }
            }).unwrap_or(String::from("")),
            phrase,
        }
    }
    pub fn edit_phrase (phrase: &Option<Arc<RwLock<Phrase>>>) -> Self {
        let phrase = phrase.clone();
        Self {
            title: "Edit:",
            time: phrase.as_ref().map(|p|format!("{}", p.read().unwrap().length)).unwrap_or(String::new()),
            phrase: Some((Moment::default(), phrase)),
        }
    }
}
