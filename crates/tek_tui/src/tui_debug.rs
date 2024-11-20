use crate::*;

impl std::fmt::Debug for TransportModel {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("TransportModel")
            .field("playing", &self.playing)
            .field("started", &self.started)
            .field("current", &self.current)
            .field("quant",   &self.quant)
            .field("sync",    &self.sync)
            .finish()
    }
}

impl std::fmt::Debug for TransportTui {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("Measure")
            .field("jack",   &self.jack)
            .field("state",  &self.state)
            .field("size",   &self.size)
            .field("cursor", &self.cursor)
            .finish()
    }
}

impl std::fmt::Debug for PhraseEditorModel {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("editor")
            .field("note_axis", &self.time_axis)
            .field("time_axis", &self.note_axis)
            .finish()
    }
}
