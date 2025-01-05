use crate::*;

pub struct ClipSelected {
    pub(crate) title: &'static str,
    pub(crate) name:  String,
    pub(crate) color: ItemPalette,
    pub(crate) time:  String,
}

render!(TuiOut: (self: ClipSelected) =>
    FieldV(self.color, self.title, format!("{} {}", self.time, self.name)));

impl ClipSelected {

    /// Shows currently playing phrase with beats elapsed
    pub fn play_phrase <T: HasPlayPhrase + HasClock> (state: &T) -> Self {
        let (name, color) = if let Some((_, Some(phrase))) = state.play_phrase() {
            let MidiClip { ref name, color, .. } = *phrase.read().unwrap();
            (name.clone(), color)
        } else {
            ("".to_string(), TuiTheme::g(64).into())
        };
        Self {
            title: "Now",
            name,
            color,
            time: state.pulses_since_start_looped()
                .map(|(times, time)|format!("{:>3}x {:>}",
                    times+1.0,
                    state.clock().timebase.format_beats_1(time)))
                .unwrap_or_else(||String::from("        "))
        }
    }

    /// Shows next phrase with beats remaining until switchover
    pub fn next_phrase <T: HasPlayPhrase> (state: &T) -> Self {
        let mut time  = String::from("--.-.--");
        let mut name  = String::from("");
        let mut color = ItemPalette::from(TuiTheme::g(64));
        if let Some((t, Some(phrase))) = state.next_phrase() {
            let phrase = phrase.read().unwrap();
            name  = phrase.name.clone();
            color = phrase.color.clone();
            time  = {
                let target  = t.pulse.get();
                let current = state.clock().playhead.pulse.get();
                if target > current {
                    let remaining = target - current;
                    format!("-{:>}", state.clock().timebase.format_beats_1(remaining))
                } else {
                    String::new()
                }
            }
        } else if let Some((t, Some(phrase))) = state.play_phrase() {
            let phrase = phrase.read().unwrap();
            if phrase.looped {
                name  = phrase.name.clone();
                color = phrase.color.clone();
                let target  = t.pulse.get() + phrase.length as f64;
                let current = state.clock().playhead.pulse.get();
                if target > current {
                    time = format!("-{:>}", state.clock().timebase.format_beats_0(target - current))
                }
            } else {
                name  = "Stop".to_string();
            }
        };
        Self { title: "Next", time, name, color, }
    }

}
