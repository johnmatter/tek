use crate::*;
#[derive(Clone, Debug)] pub enum OutputCommand { Add }
command!(|self: OutputCommand, app: Tek|match self {
    Self::Add => {
        app.midi_outs.push(JackMidiOut::new(&app.jack, &format!("{}/M", app.midi_outs.len()), &[])?);
        None
    },
});
