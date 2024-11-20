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
/// Sections in the sequencer app that may be focused
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum SequencerFocus {
    /// The menu bar is focused
    Menu,
    /// The transport (toolbar) is focused
    Transport,
    /// The phrase list (pool) is focused
    Phrases,
    /// The phrase editor (sequencer) is focused
    PhraseEditor,
}
/// Sections in the arranger app that may be focused
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ArrangerFocus {
    /// The menu bar is focused
    Menu,
    /// The transport (toolbar) is focused
    Transport,
    /// The arrangement (grid) is focused
    Arranger,
    /// The phrase list (pool) is focused
    Phrases,
    /// The phrase editor (sequencer) is focused
    PhraseEditor,
}

impl TransportFocus {
    pub fn next (&mut self) {
        *self = match self {
            Self::PlayPause => Self::Bpm,
            Self::Bpm       => Self::Quant,
            Self::Quant     => Self::Sync,
            Self::Sync      => Self::Clock,
            Self::Clock     => Self::PlayPause,
            Self::Menu => { todo!() },
        }
    }
    pub fn prev (&mut self) {
        *self = match self {
            Self::PlayPause => Self::Clock,
            Self::Bpm       => Self::PlayPause,
            Self::Quant     => Self::Bpm,
            Self::Sync      => Self::Quant,
            Self::Clock     => Self::Sync,
            Self::Menu => { todo!() },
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

//impl HasFocus for TransportTui {
    //type Item = TransportFocus;
//}

//impl FocusEnter for TransportTui {
    //type Item = TransportFocus;
    //fn focus_enter (&mut self) {
        //self.entered = true;
    //}
    //fn focus_exit (&mut self) {
        //self.entered = false;
    //}
    //fn focus_entered (&self) -> Option<Self::Item> {
        //if self.entered {
            //Some(self.focused())
        //} else {
            //None
        //}
    //}
//}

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

//impl HasFocus for SequencerTui {
    //type Item = SequencerFocus;
//}

impl FocusEnter for SequencerTui {
    type Item = SequencerFocus;
    fn focus_enter (&mut self) {
        let focused = self.focused();
        if !self.entered {
            self.entered = true;
            // TODO
        }
    }
    fn focus_exit (&mut self) {
        if self.entered {
            self.entered = false;
            // TODO
        }
    }
    fn focus_entered (&self) -> Option<Self::Item> {
        if self.entered {
            Some(self.focused())
        } else {
            None
        }
    }
}

impl FocusGrid for SequencerTui {
    type Item = SequencerFocus;
    fn focus_cursor (&self) -> (usize, usize) {
        self.cursor
    }
    fn focus_cursor_mut (&mut self) -> &mut (usize, usize) {
        &mut self.cursor
    }
    fn focus_layout (&self) -> &[&[Self::Item]] {
        use SequencerFocus::*;
        &[
            &[Menu,       Menu        ],
            &[Transport,  Transport   ],
            &[Phrases, PhraseEditor],
        ]
    }
    fn focus_update (&mut self) {
        // TODO
    }
}

impl FocusEnter for ArrangerTui {
    type Item = ArrangerFocus;
    fn focus_enter (&mut self) {
        self.entered = true;
        //use ArrangerFocus::*;
        //let focused = self.focused();
        //if !self.entered {
            //self.entered = focused == Arranger;
            //self.editor.entered = focused == PhraseEditor;
            //self.phrases.entered = focused == Phrases;
        //}
    }
    fn focus_exit (&mut self) {
        self.entered = false;
        //if self.entered {
            //self.entered = false;
            //self.editor.entered  = false;
            //self.phrases.entered = false;
        //}
    }
    fn focus_entered (&self) -> Option<Self::Item> {
        if self.entered {
            Some(self.focused())
        } else {
            None
        }
    }
}

/// Focus layout of arranger app
impl FocusGrid for ArrangerTui {
    type Item = ArrangerFocus;
    fn focus_cursor (&self) -> (usize, usize) {
        self.cursor
    }
    fn focus_cursor_mut (&mut self) -> &mut (usize, usize) {
        &mut self.cursor
    }
    fn focus_layout (&self) -> &[&[Self::Item]] {
        use ArrangerFocus::*;
        &[
            &[Menu,       Menu        ],
            &[Transport,  Transport   ],
            &[Arranger,   Arranger    ],
            &[Phrases, PhraseEditor],
        ]
    }
    fn focus_update (&mut self) {
        use ArrangerFocus::*;
        let focused = self.focused();
        if let Some(mut status_bar) = self.status_bar {
            status_bar.update(&(
                self.focused(),
                self.selected,
                focused == PhraseEditor && self.entered
            ))
        }
    }
}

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
