use crate::*;

pub struct TransportStatusBar;

impl StatusBar<Tui> for TransportStatusBar {
    fn hotkey_fg () -> Color {
        TuiTheme::hotkey_fg()
    }
}

impl Content for TransportStatusBar {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        todo!();
        ""
    }
}
