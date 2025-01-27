use crate::*;
#[derive(Clone, Debug)] pub enum SceneCommand {
    Add,
    Del(usize),
    Swap(usize, usize),
    SetSize(usize),
    SetZoom(usize),
    SetColor(usize, ItemPalette),
    Enqueue(usize),
}
atom_command!(SceneCommand: |app: Tek| {
    ("add" [] Some(Self::Add))
    ("del" [a: usize] Some(Self::Del(0)))
    ("zoom" [a: usize] Some(Self::SetZoom(a.unwrap())))
    ("color" [a: usize] Some(Self::SetColor(a.unwrap(), ItemPalette::G[128])))
    ("enqueue" [a: usize] Some(Self::Enqueue(a.unwrap())))
    ("swap" [a: usize, b: usize] Some(Self::Swap(a.unwrap(), b.unwrap())))
});
command!(|self: SceneCommand, app: Tek|match self {
    Self::Add => {
        use Selection::*;
        let index = app.scene_add(None, None)?.0;
        app.selected = match app.selected {
            Scene(s)   => Scene(index),
            Clip(t, s) => Clip(t, index),
            _ => app.selected
        };
        Some(Self::Del(index))
    },
    Self::Del(index) => { app.scene_del(index); None },
    Self::SetColor(index, color) => {
        let old = app.scenes[index].color;
        app.scenes[index].color = color;
        Some(Self::SetColor(index, old))
    },
    Self::Enqueue(scene) => {
        for track in 0..app.tracks.len() {
            app.tracks[track].player.enqueue_next(app.scenes[scene].clips[track].as_ref());
        }
        None
    },
    _ => None
});
