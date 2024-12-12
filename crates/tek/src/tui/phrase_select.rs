use crate::*;

pub struct PhraseSelector {
    pub(crate) title:   &'static str,
    pub(crate) name:    String,
    pub(crate) color:   ItemPalette,
    pub(crate) time:    String,
}

// TODO: Display phrases always in order of appearance
render!(|self: PhraseSelector|Tui::fixed_y(1, lay!(move|add|{
    add(&Tui::push_x(1, Tui::fg(TuiTheme::g(240), self.title)))?;
    add(&Tui::bg(self.color.base.rgb, Tui::fill_x(Tui::inset_x(1, Tui::fill_x(Tui::at_e(Tui::fg(self.color.lightest.rgb, &self.time)))))))?;
    Ok(())
})));
impl PhraseSelector {
    // beats elapsed
    pub fn play_phrase <T: HasPlayPhrase + HasClock> (state: &T) -> Self {
        let (name, color) = if let Some((_, Some(phrase))) = state.play_phrase() {
            let Phrase { ref name, color, .. } = *phrase.read().unwrap();
            (name.clone(), color)
        } else {
            ("".to_string(), ItemPalette::from(TuiTheme::g(64)))
        };
        let time = if let Some(elapsed) = state.pulses_since_start_looped() {
            format!("+{:>}", state.clock().timebase.format_beats_0(elapsed))
        } else {
            String::from("")
        };
        Self { title: "Now:", time, name, color, }
    }
    // beats until switchover
    pub fn next_phrase <T: HasPlayPhrase> (state: &T) -> Self {
        let (time, name, color) = if let Some((t, Some(phrase))) = state.next_phrase() {
            let Phrase { ref name, color, .. } = *phrase.read().unwrap();
            let time = {
                let target  = t.pulse.get();
                let current = state.clock().playhead.pulse.get();
                if target > current {
                    let remaining = target - current;
                    format!("-{:>}", state.clock().timebase.format_beats_0(remaining))
                } else {
                    String::new()
                }
            };
            (time, name.clone(), color)
        } else {
            ("".into(), "".into(), TuiTheme::g(64).into())
        };
        Self { title: "Next:", time, name, color, }
    }
    pub fn edit_phrase (phrase: &Option<Arc<RwLock<Phrase>>>) -> Self {
        let (time, name, color) = if let Some(phrase) = phrase {
            let phrase = phrase.read().unwrap();
            (format!("{}", phrase.length), phrase.name.clone(), phrase.color)
        } else {
            ("".to_string(), "".to_string(), ItemPalette::from(TuiTheme::g(64)))
        };
        Self { title: "Editing:", time, name, color }
    }
}
