use crate::*;
use ClockCommand::{Play, Pause};
use KeyCode::{Char, Delete, Tab};

#[derive(Clone, Debug)] pub enum ArrangerCommand {
    Undo,
    Redo,
    Clear,
    Color(ItemPalette),
    Clock(ClockCommand),
    Scene(ArrangerSceneCommand),
    Track(ArrangerTrackCommand),
    Clip(ArrangerClipCommand),
    Select(ArrangerSelection),
    Zoom(usize),
    Phrases(PhrasesCommand),
    Editor(PhraseCommand),
    ShowPool(bool),
    GetClip(usize, usize),
    PutClip(usize, usize, Option<Arc<RwLock<Phrase>>>),
    EnqueueClip(usize, usize),
    EnqueueScene(usize),
    StopAll,
}
#[derive(Clone, Debug)]
pub enum ArrangerTrackCommand {
    Add,
    Delete(usize),
    Stop(usize),
    Swap(usize, usize),
    SetSize(usize),
    SetZoom(usize),
    SetColor(usize, ItemPalette),
}
#[derive(Clone, Debug)]
pub enum ArrangerSceneCommand {
    Add,
    Delete(usize),
    Swap(usize, usize),
    SetSize(usize),
    SetZoom(usize),
    SetColor(usize, ItemPalette),
}
#[derive(Clone, Debug)]
pub enum ArrangerClipCommand {
    Play,
    Get(usize, usize),
    Set(usize, usize, Option<Arc<RwLock<Phrase>>>),
    Edit(Option<Arc<RwLock<Phrase>>>),
    SetLoop(bool),
    SetColor(ItemPalette),
}

input_to_command!(ArrangerCommand: <Tui>|state: ArrangerTui, input|{
    use ArrangerSelection    as Selected;
    use ArrangerSceneCommand as Scene;
    use ArrangerTrackCommand as Track;
    use ArrangerClipCommand  as Clip;
    // WSAD navigation, Q launches, E edits, PgUp/Down pool, Arrows editor
    match input.event() {
        // TODO: u: undo
        key_pat!(Char('u')) => { todo!("undo") },
        // TODO: Shift-U: redo
        key_pat!(Char('U')) => { todo!("redo") },
        // TODO: k: toggle on-screen keyboard
        key_pat!(Ctrl-Char('k')) => { todo!("keyboard") },
        // Transport: Play/pause
        key_pat!(Char(' ')) =>
            Self::Clock(if state.clock().is_stopped() { Play(None) } else { Pause(None) }),
        // Transport: Play from start or rewind to start
        key_pat!(Shift-Char(' ')) =>
            Self::Clock(if state.clock().is_stopped() { Play(Some(0)) } else { Pause(Some(0)) }),
        key_pat!(Char('e')) =>
            Self::Editor(PhraseCommand::Show(Some(state.phrases.phrase().clone()))),
        key_pat!(Char('l')) =>
            Self::Clip(ArrangerClipCommand::SetLoop(false)),
        key_pat!(Ctrl-Char('a')) =>
            Self::Scene(ArrangerSceneCommand::Add),
        key_pat!(Ctrl-Char('t')) =>
            Self::Track(ArrangerTrackCommand::Add),
        key_pat!(Char('0')) => match state.selected() {
            Selected::Mix          => Self::StopAll,
            Selected::Track(_t)    => return None,
            Selected::Scene(_s)    => return None,
            Selected::Clip(_t, _s) => return None,
        },
        // Tab: Toggle visibility of phrase pool column
        key_pat!(Tab) =>
            Self::ShowPool(!state.show_pool),
        _ => {
            let t_len = state.tracks.len();
            let s_len = state.scenes.len();
            match state.selected() {
                Selected::Clip(t, s) => match input.event() {
                    key_pat!(Char('w')) => Some(Self::Select(if s > 0 { Selected::Clip(t, s - 1) } else { Selected::Track(t) })),
                    key_pat!(Char('s')) => Some(Self::Select(Selected::Clip(t, (s + 1).min(s_len.saturating_sub(1))))),
                    key_pat!(Char('a')) => Some(Self::Select(if t > 0 { Selected::Clip(t - 1, s) } else { Selected::Scene(s) })),
                    key_pat!(Char('d')) => Some(Self::Select(Selected::Clip((t + 1).min(t_len.saturating_sub(1)), s))),
                    key_pat!(Char(',')) => Some(Self::Clip(Clip::Set(t, s, None))),
                    key_pat!(Char('.')) => Some(Self::Clip(Clip::Set(t, s, None))),
                    key_pat!(Char('<')) => Some(Self::Clip(Clip::Set(t, s, None))),
                    key_pat!(Char('>')) => Some(Self::Clip(Clip::Set(t, s, None))),
                    key_pat!(Char('g')) => Some(Self::Phrases(PhrasesCommand::Select(0))),
                    key_pat!(Char('p')) => Some(Self::PutClip(t, s, Some(state.phrases.phrase().clone()))),
                    key_pat!(Char('q')) => Some(Self::EnqueueClip(t, s)),
                    key_pat!(Delete)    => Some(Self::Clip(Clip::Set(t, s, None))),
                    //key_pat!(Char('c')) => Cmd::Clip(Clip::Color(t, s, ItemPalette::random())),
                    //key_pat!(Char('g')) => Cmd::Clip(Clip(Clip::Get(t, s))),
                    //key_pat!(Char('s')) => Cmd::Clip(Clip(Clip::Set(t, s))),
                    _ => None
                },
                Selected::Scene(s)   => match input.event() {
                    key_pat!(Char('w')) => Some(Self::Select(if s > 0 { Selected::Scene(s - 1) } else { Selected::Mix })),
                    key_pat!(Char('s')) => Some(Self::Select(Selected::Scene((s + 1).min(s_len.saturating_sub(1))))),
                    key_pat!(Char('d')) => Some(Self::Select(Selected::Clip(0, s))),
                    key_pat!(Char(',')) => Some(Self::Scene(Scene::Swap(s, s - 1))),
                    key_pat!(Char('.')) => Some(Self::Scene(Scene::Swap(s, s + 1))),
                    key_pat!(Char('<')) => Some(Self::Scene(Scene::Swap(s, s - 1))),
                    key_pat!(Char('>')) => Some(Self::Scene(Scene::Swap(s, s + 1))),
                    key_pat!(Char('c')) => Some(Self::Scene(Scene::SetColor(s, ItemPalette::random()))),
                    key_pat!(Char('q')) => Some(Self::EnqueueScene(s)),
                    key_pat!(Delete)    => Some(Self::Scene(Scene::Delete(s))),
                    //key_pat!(Char('c')) => Cmd::Track(Scene::Color(s, ItemPalette::random())),
                    _ => None
                },
                Selected::Track(t)   => match input.event() {
                    key_pat!(Char('s')) => Some(Self::Select(Selected::Clip(t, 0))),
                    key_pat!(Char('a')) => Some(Self::Select(if t > 0 { Selected::Track(t - 1) } else { Selected::Mix })),
                    key_pat!(Char('d')) => Some(Self::Select(Selected::Track((t + 1).min(t_len.saturating_sub(1))))),
                    key_pat!(Char('c')) => Some(Self::Track(Track::SetColor(t, ItemPalette::random()))),
                    key_pat!(Char(',')) => Some(Self::Track(Track::Swap(t, t - 1))),
                    key_pat!(Char('.')) => Some(Self::Track(Track::Swap(t, t + 1))),
                    key_pat!(Char('<')) => Some(Self::Track(Track::Swap(t, t - 1))),
                    key_pat!(Char('>')) => Some(Self::Track(Track::Swap(t, t + 1))),
                    key_pat!(Delete)    => Some(Self::Track(Track::Delete(t))),
                    //key_pat!(Char('c')) => Cmd::Track(Track::Color(t, ItemPalette::random())),
                    _ => return None
                },
                Selected::Mix        => match input.event() {
                    // 0: Enqueue phrase 0 (stop all)
                    key_pat!(Char('0')) => Some(Self::StopAll),
                    key_pat!(Char('s')) => Some(Self::Select(Selected::Scene(0))),
                    key_pat!(Char('d')) => Some(Self::Select(Selected::Track(0))),
                    key_pat!(Delete)    => Some(Self::Clear),
                    key_pat!(Char('c')) => Some(Self::Color(ItemPalette::random())),
                    _ => None
                },
            }
        }.or_else(||if let Some(command) = PhraseCommand::input_to_command(&state.editor, input) {
            Some(Self::Editor(command))
        } else if let Some(command) = PhrasesCommand::input_to_command(&state.phrases, input) {
            Some(Self::Phrases(command))
        } else {
            None
        })?
    }
});
command!(|self:ArrangerCommand,state:ArrangerTui|match self {
    Self::Scene(cmd)  => cmd.execute(state)?.map(Self::Scene),
    Self::Track(cmd)  => cmd.execute(state)?.map(Self::Track),
    Self::Clip(cmd)   => cmd.execute(state)?.map(Self::Clip),
    Self::Editor(cmd) => cmd.execute(&mut state.editor)?.map(Self::Editor),
    Self::Clock(cmd)  => cmd.execute(state)?.map(Self::Clock),
    Self::Zoom(_)     => { todo!(); },
    Self::Select(selected) => {
        *state.selected_mut() = selected;
        None
    },
    Self::Color(palette) => {
        let old = state.color;
        state.color = palette;
        Some(Self::Color(old))
    },
    Self::ShowPool(show) => {
        state.show_pool = show;
        None
    },
    Self::Phrases(cmd) => {
        let mut default = |cmd: PhrasesCommand|{
            cmd.execute(&mut state.phrases).map(|x|x.map(Self::Phrases))
        };
        match cmd {
            // autoselect: automatically load selected phrase in editor
            PhrasesCommand::Select(_) => {
                let undo = default(cmd)?;
                state.editor.set_phrase(Some(state.phrases.phrase()));
                undo
            },
            // update color in all places simultaneously
            PhrasesCommand::Phrase(PhrasePoolCommand::SetColor(index, _)) => {
                let undo = default(cmd)?;
                state.editor.set_phrase(Some(state.phrases.phrase()));
                undo
            },
            _ => default(cmd)?
        }
    },
    Self::Undo => { todo!() },
    Self::Redo => { todo!() },
    Self::Clear => { todo!() },
    Self::GetClip(track, scene) => { todo!() },
    Self::PutClip(track, scene, phrase) => {
        let old = state.scenes[scene].clips[track].clone();
        state.scenes[scene].clips[track] = phrase;
        Some(Self::PutClip(track, scene, old))
    },
    Self::EnqueueClip(track, scene) => {
        state.tracks[track].player.enqueue_next(state.scenes[scene].clips[track].as_ref());
        None
    },
    Self::EnqueueScene(scene) => {
        for track in 0..state.tracks.len() {
            state.tracks[track].player.enqueue_next(state.scenes[scene].clips[track].as_ref());
        }
        None
    },
    Self::StopAll => {
        for track in 0..state.tracks.len() {
            state.tracks[track].player.enqueue_next(None);
        }
        None
    },
});
command!(|self: ArrangerTrackCommand, state: ArrangerTui|match self {
    Self::SetColor(index, color) => {
        let old = state.tracks[index].color;
        state.tracks[index].color = color;
        Some(Self::SetColor(index, old))
    },
    Self::Stop(track) => {
        state.tracks[track].player.enqueue_next(None);
        None
    },
    _ => None
});
command!(|self:ArrangerSceneCommand,state:ArrangerTui|match self {
    Self::Delete(index) => {
        state.scene_del(index);
        None
    },
    Self::SetColor(index, color) => {
        let old = state.scenes[index].color;
        state.scenes[index].color = color;
        Some(Self::SetColor(index, old))
    },
    _ => None
});
command!(|self:ArrangerClipCommand, _state:ArrangerTui|match self {
    _ => None
});
