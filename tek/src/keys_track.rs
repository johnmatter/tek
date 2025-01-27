use crate::*;
#[derive(Clone, Debug)] pub enum TrackCommand {
    Add,
    Del(usize),
    Stop(usize),
    Swap(usize, usize),
    SetSize(usize),
    SetZoom(usize),
    SetColor(usize, ItemPalette),
    TogglePlay,
    ToggleSolo,
    ToggleRecord,
    ToggleMonitor,
}
atom_command!(TrackCommand: |app: Tek| {
    ("add"   [] Some(Self::Add))
    ("size"  [a: usize] Some(Self::SetSize(a.unwrap())))
    ("zoom"  [a: usize] Some(Self::SetZoom(a.unwrap())))
    ("color" [a: usize] Some(Self::SetColor(a.unwrap(), ItemPalette::random())))
    ("del"   [a: usize] Some(Self::Del(a.unwrap())))
    ("stop"  [a: usize] Some(Self::Stop(a.unwrap())))
    ("swap"  [a: usize, b: usize] Some(Self::Swap(a.unwrap(), b.unwrap())))
    ("play"  [] Some(Self::TogglePlay))
    ("solo"  [] Some(Self::ToggleSolo))
    ("rec"   [] Some(Self::ToggleRecord))
    ("mon"   [] Some(Self::ToggleMonitor))
});
command!(|self: TrackCommand, app: Tek|match self {
    Self::Add => {
        use Selection::*;
        let index = app.track_add(None, None, &[], &[])?.0;
        app.selected = match app.selected {
            Track(t)   => Track(index),
            Clip(t, s) => Clip(index, s),
            _ => app.selected
        };
        Some(Self::Del(index))
    },
    Self::Del(index)  => { app.track_del(index); None },
    Self::Stop(track) => { app.tracks[track].player.enqueue_next(None); None },
    Self::SetColor(index, color) => {
        let old = app.tracks[index].color;
        app.tracks[index].color = color;
        Some(Self::SetColor(index, old))
    },
    Self::TogglePlay => {
        Some(Self::TogglePlay)
    },
    Self::ToggleSolo => {
        Some(Self::ToggleSolo)
    },
    Self::ToggleRecord => {
        if let Some(t) = app.selected.track() {
            app.tracks[t-1].player.recording = !app.tracks[t-1].player.recording;
        }
        Some(Self::ToggleRecord)
    },
    Self::ToggleMonitor => {
        if let Some(t) = app.selected.track() {
            app.tracks[t-1].player.monitoring = !app.tracks[t-1].player.monitoring;
        }
        Some(Self::ToggleMonitor)
    },
    _ => None
});
