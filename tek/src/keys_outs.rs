use crate::*;
#[derive(Clone, Debug)] pub enum OutputCommand { Add }
atom_command!(OutputCommand: |app: Tek| {
    ("add" [] Some(Self::Add))
});
command!(|self: OutputCommand, app: Tek|match self {
    Self::Add => {
        app.midi_outs.push(JackMidiOut::new(&app.jack, &format!("{}/M", app.midi_outs.len()), &[])?);
        app.redraw_arranger();
        None
    },
});
