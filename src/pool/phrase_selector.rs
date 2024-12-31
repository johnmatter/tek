use crate::*;

pub struct PhraseSelector {
    pub(crate) title: &'static str,
    pub(crate) name:  String,
    pub(crate) color: ItemPalette,
    pub(crate) time:  String,
}

// TODO: Display phrases always in order of appearance
render!(Tui: (self: PhraseSelector) => Fixed::xy(24, 1, row!([
    Tui::fg(self.color.lightest.rgb, Tui::bold(true, &self.title)),
    Tui::fg_bg(self.color.lighter.rgb, self.color.base.rgb, row!([
        format!("{:8}", &self.name[0..8.min(self.name.len())]),
        Tui::bg(self.color.dark.rgb, &self.time),
    ])),
])));

impl PhraseSelector {

    // beats elapsed
    pub fn play_phrase <T: HasPlayPhrase + HasClock> (state: &T) -> Self {
        let (name, color) = if let Some((_, Some(phrase))) = state.play_phrase() {
            let MidiClip { ref name, color, .. } = *phrase.read().unwrap();
            (name.clone(), color)
        } else {
            ("".to_string(), ItemPalette::from(TuiTheme::g(64)))
        };
        let time = if let Some(elapsed) = state.pulses_since_start_looped() {
            format!("+{:>}", state.clock().timebase.format_beats_0(elapsed))
        } else {
            String::from("        ")
        };
        Self { title: "Now:|", time, name, color, }
    }

    // beats until switchover
    pub fn next_phrase <T: HasPlayPhrase> (state: &T) -> Self {
        let (time, name, color) = if let Some((t, Some(phrase))) = state.next_phrase() {
            let MidiClip { ref name, color, .. } = *phrase.read().unwrap();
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
        } else if let Some((_, Some(phrase))) = state.play_phrase() {
            let phrase = phrase.read().unwrap();
            if phrase.looped {
                ("       ".into(), phrase.name.clone(), phrase.color)
            } else {
                ("       ".into(), "        ".into(), TuiTheme::g(64).into())
            }
        } else {
            ("        ".into(), "        ".into(), TuiTheme::g(64).into())
        };
        Self { title: " Next|", time, name, color, }
    }

}
