use crate::*;

/// Status bar for sequencer app
pub enum SequencerStatusBar {
    Transport,
    PhrasePool,
    PhraseEditor,
}

impl StatusBar<Tui> for SequencerStatusBar {
    fn hotkey_fg () -> Color {
        TuiTheme::hotkey_fg()
    }
}

impl Content for SequencerStatusBar {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        todo!();
        ""
    }
}
