use crate::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AppFocus<T: Copy + Debug + PartialEq> {
    /// The menu bar is focused
    Menu,
    /// The app content is focused
    Content(T)
}

/// Which item of the transport toolbar is focused
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransportFocus {
    Bpm,
    Sync,
    PlayPause,
    Clock,
    Quant,
}
/// Sections in the sequencer app that may be focused
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum SequencerFocus {
    /// The transport (toolbar) is focused
    Transport(TransportFocus),
    /// The phrase list (pool) is focused
    Phrases,
    /// The phrase editor (sequencer) is focused
    PhraseEditor,
}
/// Sections in the arranger app that may be focused
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ArrangerFocus {
    /// The transport (toolbar) is focused
    Transport(TransportFocus),
    /// The arrangement (grid) is focused
    Arranger,
    /// The phrase list (pool) is focused
    Phrases,
    /// The phrase editor (sequencer) is focused
    PhraseEditor,
}

pub trait FocusWrap<T> {
    fn wrap <'a, W: Widget<Engine = Tui>> (self, focus: T, content: &'a W)
        -> impl Widget<Engine = Tui> + 'a;
}

impl FocusWrap<TransportFocus> for TransportFocus {
    fn wrap <'a, W: Widget<Engine = Tui>> (self, focus: TransportFocus, content: &'a W)
        -> impl Widget<Engine = Tui> + 'a
    {
        let focused   = focus == self;
        let corners   = focused.then_some(CORNERS);
        let highlight = focused.then_some(Background(Color::Rgb(60, 70, 50)));
        lay!(corners, highlight, *content)
    }
}

impl FocusWrap<TransportFocus> for Option<TransportFocus> {
    fn wrap <'a, W: Widget<Engine = Tui>> (self, focus: TransportFocus, content: &'a W)
        -> impl Widget<Engine = Tui> + 'a
    {
        let focused   = Some(focus) == self;
        let corners   = focused.then_some(CORNERS);
        let highlight = focused.then_some(Background(Color::Rgb(60, 70, 50)));
        lay!(corners, highlight, *content)
    }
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
}

macro_rules! impl_focus {
    ($Struct:ident $Focus:ident $Grid:expr) => {
        impl HasFocus for $Struct {
            type Item = AppFocus<$Focus>;
            /// Get the currently focused item.
            fn focused (&self) -> Self::Item {
                self.focus.inner()
            }
            /// Get the currently focused item.
            fn set_focused (&mut self, to: Self::Item) {
                self.focus.set_inner(to)
            }
        }
        impl HasEnter for $Struct {
            /// Get the currently focused item.
            fn entered (&self) -> bool {
                self.focus.is_entered()
            }
            /// Get the currently focused item.
            fn set_entered (&mut self, entered: bool) {
                if entered {
                    self.focus.to_entered()
                } else {
                    self.focus.to_focused()
                }
            }
        }
        impl FocusGrid for $Struct {
            fn focus_cursor (&self) -> (usize, usize) {
                self.cursor
            }
            fn focus_cursor_mut (&mut self) -> &mut (usize, usize) {
                &mut self.cursor
            }
            fn focus_layout (&self) -> &[&[AppFocus<$Focus>]] {
                use AppFocus::*;
                use $Focus::*;
                &$Grid
            }
        }
    }
}

impl_focus!(TransportTui TransportFocus [
    &[Menu],
    &[Content(Bpm), Content(Sync), Content(PlayPause), Content(Clock), Content(Quant)],
]);

impl_focus!(SequencerTui SequencerFocus [
    &[
        Menu,
        Menu,
        Menu,
        Menu,
        Menu,
    ], &[
        Content(Transport(TransportFocus::Bpm)),
        Content(Transport(TransportFocus::Sync)),
        Content(Transport(TransportFocus::PlayPause)),
        Content(Transport(TransportFocus::Clock)),
        Content(Transport(TransportFocus::Quant))
    ], &[
        Content(Phrases),
        Content(Phrases),
        Content(PhraseEditor),
        Content(PhraseEditor),
        Content(PhraseEditor),
    ],
]);

impl_focus!(ArrangerTui  ArrangerFocus [
    &[
        Menu,
        Menu,
        Menu,
        Menu,
        Menu,
    ], &[
        Content(Transport(TransportFocus::Bpm)),
        Content(Transport(TransportFocus::Sync)),
        Content(Transport(TransportFocus::PlayPause)),
        Content(Transport(TransportFocus::Clock)),
        Content(Transport(TransportFocus::Quant))
    ], &[
        Content(Arranger),
        Content(Arranger),
        Content(Arranger),
        Content(Arranger),
        Content(Arranger),
    ], &[
        Content(Phrases),
        Content(Phrases),
        Content(PhraseEditor),
        Content(PhraseEditor),
        Content(PhraseEditor),
    ],
]);

/// Focused field of `PhraseLength`
#[derive(Copy, Clone, Debug)]
pub enum PhraseLengthFocus {
    /// Editing the number of bars
    Bar,
    /// Editing the number of beats
    Beat,
    /// Editing the number of ticks
    Tick,
}

impl PhraseLengthFocus {
    pub fn next (&mut self) {
        *self = match self {
            Self::Bar  => Self::Beat,
            Self::Beat => Self::Tick,
            Self::Tick => Self::Bar,
        }
    }
    pub fn prev (&mut self) {
        *self = match self {
            Self::Bar  => Self::Tick,
            Self::Beat => Self::Bar,
            Self::Tick => Self::Beat,
        }
    }
}
