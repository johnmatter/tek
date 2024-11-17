use crate::*;

/// Which item of the transport toolbar is focused
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TransportFocus {
    Menu,
    Bpm,
    Sync,
    PlayPause,
    Clock,
    Quant,
}

impl TransportFocus {
    pub fn next (&mut self) {
        *self = match self {
            Self::PlayPause => Self::Bpm,
            Self::Bpm       => Self::Quant,
            Self::Quant     => Self::Sync,
            Self::Sync      => Self::Clock,
            Self::Clock     => Self::PlayPause,
        }
    }
    pub fn prev (&mut self) {
        *self = match self {
            Self::PlayPause => Self::Clock,
            Self::Bpm       => Self::PlayPause,
            Self::Quant     => Self::Bpm,
            Self::Sync      => Self::Quant,
            Self::Clock     => Self::Sync,
        }
    }
    pub fn wrap <'a, W: Widget<Engine = Tui>> (
        self, parent_focus: bool, focus: Self, widget: &'a W
    ) -> impl Widget<Engine = Tui> + 'a {
        let focused   = parent_focus && focus == self;
        let corners   = focused.then_some(CORNERS);
        let highlight = focused.then_some(Background(Color::Rgb(60, 70, 50)));
        lay!(corners, highlight, *widget)
    }
}

impl HasFocus for TransportTui {
    type Item = TransportFocus;
}

impl FocusEnter for TransportTui {
    type Item = TransportFocus;
    fn focus_enter (&mut self) {
        self.entered = true;
    }
    fn focus_exit (&mut self) {
        self.entered = false;
    }
    fn focus_entered (&self) -> Option<Self::Item> {
        if self.entered {
            Some(self.focused())
        } else {
            None
        }
    }
}

impl FocusGrid for TransportTui {
    type Item = TransportFocus;
    fn focus_cursor (&self) -> (usize, usize) {
        self.cursor
    }
    fn focus_cursor_mut (&mut self) -> &mut (usize, usize) {
        &mut self.cursor
    }
    fn focus_layout (&self) -> &[&[Self::Item]] {
        use TransportFocus::*;
        &[
            &[Menu],
            &[Bpm, Sync, PlayPause, Clock, Quant],
        ]
    }
    fn focus_update (&mut self) {
        // TODO
    }
}
