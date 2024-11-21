// Not all fields are included here. Add as needed.

use crate::*;

use std::fmt::{Debug, Formatter, Error};
type DebugResult = std::result::Result<(), Error>;

impl Debug for ClockModel {
    fn fmt (&self, f: &mut Formatter<'_>) -> DebugResult {
        f.debug_struct("editor")
            .field("playing", &self.playing)
            .field("started", &self.started)
            .field("current", &self.current)
            .field("quant",   &self.quant)
            .field("sync",    &self.sync)
            .finish()
    }
}

impl Debug for TransportModel {
    fn fmt (&self, f: &mut Formatter<'_>) -> DebugResult {
        f.debug_struct("TransportModel")
            .field("clock", &self.clock)
            .field("focus", &self.focus)
            .finish()
    }
}

impl Debug for TransportTui {
    fn fmt (&self, f: &mut Formatter<'_>) -> DebugResult {
        f.debug_struct("Measure")
            .field("jack",   &self.jack)
            .field("state",  &self.state)
            .field("size",   &self.size)
            .field("cursor", &self.cursor)
            .finish()
    }
}

impl Debug for PhraseEditorModel {
    fn fmt (&self, f: &mut Formatter<'_>) -> DebugResult {
        f.debug_struct("editor")
            .field("note_axis", &self.time_axis)
            .field("time_axis", &self.note_axis)
            .finish()
    }
}

impl Debug for PhrasePlayerModel {
    fn fmt (&self, f: &mut Formatter<'_>) -> DebugResult {
        f.debug_struct("editor")
            .field("clock",       &self.clock)
            .field("play_phrase", &self.play_phrase)
            .field("next_phrase", &self.next_phrase)
            .finish()
    }
}
