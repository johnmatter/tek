use crate::*;
use EdnItem::*;
use ClockCommand::{Play, Pause};
use KeyCode::{Tab, Char};
use SequencerCommand as SeqCmd;
use GrooveboxCommand as GrvCmd;
use ArrangerCommand  as ArrCmd;
use SamplerCommand  as SmplCmd;
use MidiEditCommand as EditCmd;
use MidiPoolCommand as PoolCmd;

handle!(TuiIn: |self: App, input| Ok(None));
//handle!(TuiIn: |self: Sequencer, input|SequencerCommand::execute_with_state(self, input.event()));
//handle!(TuiIn: |self: Groovebox, input|GrooveboxCommand::execute_with_state(self, input.event()));
//handle!(TuiIn: |self: Arranger,  input|ArrangerCommand::execute_with_state(self,  input.event()));

#[derive(Clone, Debug)] pub enum AppCommand {
    Clear,
    Clip(ClipCommand),
    Clock(ClockCommand),
    Color(ItemPalette),
    Compact(bool),
    Editor(MidiEditCommand),
    Enqueue(Option<Arc<RwLock<MidiClip>>>),
    History(isize),
    Pool(PoolCommand),
    Sampler(SamplerCommand),
    Scene(SceneCommand),
    Select(ArrangerSelection),
    StopAll,
    Track(TrackCommand),
    Zoom(usize),
}
impl EdnCommand<App> for AppCommand {
    fn from_edn <'a> (state: &App, head: &EdnItem<&str>, tail: &'a [EdnItem<String>]) -> Self {
        match (head, tail) {
            (Key("clear"),    [         ]) =>
                Self::Clear,
            (Key("clip"),     [a, b @ ..]) =>
                Self::Clip(ClipCommand::from_edn(state, &a.to_ref(), b)),
            (Key("clock"),    [a, b @ ..]) =>
                Self::Clock(ClockCommand::from_edn(state, &a.to_ref(), b)),
            (Key("color"),    [a        ]) =>
                Self::Color(ItemPalette::default()),
            (Key("compact"),  [a        ]) =>
                Self::Compact(true),
            (Key("editor"),   [a, b @ ..]) =>
                Self::Editor(MidiEditCommand::from_edn(state, &a.to_ref(), b)),
            (Key("enqueue"),  [a        ]) =>
                Self::Enqueue(None),
            (Key("history"),  [a        ]) =>
                Self::History(0),
            (Key("pool"),     [a, b @ ..]) =>
                Self::Pool(PoolCommand::from_edn(state, &a.to_ref(), b)),
            (Key("sampler"),  [a, b @ ..]) =>
                Self::Sampler(SamplerCommand::from_edn(state, &a.to_ref(), b)),
            (Key("scene"),    [a, b @ ..]) =>
                Self::Scene(SceneCommand::from_edn(state, &a.to_ref(), b)),
            (Key("select"),   [a        ]) =>
                Self::Select(ArrangerSelection::Mix),
            (Key("stop-all"), [         ]) =>
                Self::StopAll,
            (Key("track"),    [a, b @ ..]) =>
                Self::Track(TrackCommand::from_edn(state, &a.to_ref(), b)),
            (Key("zoom"),     [a        ]) =>
                Self::Zoom(0),
            _ => panic!(),
        }
    }
}
command!(|self: AppCommand, state: App|match self {
    Self::Clear          => { todo!() },
    Self::Zoom(_)        => { todo!(); },
    Self::History(delta) => { todo!("undo/redo") },

    Self::Select(s)  => { state.selected = s; None },
    Self::Clock(cmd) => cmd.delegate(state, Self::Clock)?,
    Self::Scene(cmd) => match cmd {
        SceneCommand::Add        => { state.scene_add(None, None)?; None }
        SceneCommand::Del(index) => { state.scene_del(index);       None },
        SceneCommand::SetColor(index, color) => {
            let old = state.scenes[index].color;
            state.scenes[index].color = color;
            Some(SceneCommand::SetColor(index, old))
        },
        SceneCommand::Enqueue(scene) => {
            for track in 0..state.tracks.len() {
                state.tracks[track].player.enqueue_next(state.scenes[scene].clips[track].as_ref());
            }
            None
        },
        _ => None
    }.map(Self::Scene),
    Self::Track(cmd) => match cmd {
        TrackCommand::Add         => { state.track_add(None, None)?; None },
        TrackCommand::Del(index)  => { state.track_del(index);       None },
        TrackCommand::Stop(track) => { state.tracks[track].player.enqueue_next(None); None },
        TrackCommand::SetColor(index, color) => {
            let old = state.tracks[index].color;
            state.tracks[index].color = color;
            Some(TrackCommand::SetColor(index, old))
        },
        _ => None
    }.map(Self::Track),
    Self::Clip(cmd) => match cmd {
        ClipCommand::Get(track, scene) => { todo!() },
        ClipCommand::Put(track, scene, clip) => {
            let old = state.scenes[scene].clips[track].clone();
            state.scenes[scene].clips[track] = clip;
            Some(ClipCommand::Put(track, scene, old))
        },
        ClipCommand::Enqueue(track, scene) => {
            state.tracks[track].player.enqueue_next(state.scenes[scene].clips[track].as_ref());
            None
        },
        _ => None
    }.map(Self::Clip),

    Self::Editor(cmd)    =>
        state.editor.as_mut().map(|editor|cmd.delegate(editor, Self::Editor)).transpose()?.flatten(),
    Self::Sampler(cmd)   =>
        state.sampler.as_mut().map(|sampler|cmd.delegate(sampler, Self::Sampler)).transpose()?.flatten(),
    Self::Enqueue(clip)  =>
        state.player.as_mut().map(|player|{player.enqueue_next(clip.as_ref());None}).flatten(),
    Self::StopAll        => {
        for track in 0..state.tracks.len() { state.tracks[track].player.enqueue_next(None); }
        None
    },
    Self::Color(palette) => {
        let old = state.color;
        state.color = palette;
        Some(Self::Color(old))
    },

    Self::Pool(cmd) => if let Some(pool) = state.pool.as_mut() {
        let undo = cmd.clone().delegate(pool, Self::Pool)?;
        if let Some(editor) = state.editor.as_mut() {
            match cmd {
                // autoselect: automatically load selected clip in editor
                // autocolor:  update color in all places simultaneously
                PoolCommand::Select(_) | PoolCommand::Clip(PoolCmd::SetColor(_, _)) =>
                    editor.set_clip(pool.clip().as_ref()),
                _ => {}
            }
        };
        undo
    } else {
        None
    },

    Self::Compact(compact) => if state.compact != compact {
        state.compact = compact;
        Some(Self::Compact(!compact))
    } else {
        None
    },
});
#[derive(Clone, Debug)] pub enum ClipCommand {
    Get(usize, usize),
    Put(usize, usize, Option<Arc<RwLock<MidiClip>>>),
    Enqueue(usize, usize),
    Edit(Option<Arc<RwLock<MidiClip>>>),
    SetLoop(usize, usize, bool),
    SetColor(usize, usize, ItemPalette),
}
impl EdnCommand<App> for ClipCommand {
    fn from_edn <'a> (state: &App, head: &EdnItem<&str>, tail: &'a [EdnItem<String>]) -> Self {
        match (head, tail) {
            (Key("get"),      [a, b     ]) => Self::Get(0, 0),
            (Key("put"),      [a, b, c  ]) => Self::Put(0, 0, None),
            (Key("enqueue"),  [a, b     ]) => Self::Enqueue(0, 0),
            (Key("edit"),     [a        ]) => Self::Edit(None),
            (Key("loop"),     [a, b, c  ]) => Self::SetLoop(0, 0, true),
            (Key("color"),    [a, b, c  ]) => Self::SetColor(0, 0, ItemPalette::random()),
            _ => panic!(),
        }
    }
}
command!(|self: ClipCommand, state: App|match self { _ => todo!("clip command") });
#[derive(Clone, Debug)] pub enum SceneCommand {
    Add,
    Del(usize),
    Swap(usize, usize),
    SetSize(usize),
    SetZoom(usize),
    SetColor(usize, ItemPalette),
    Enqueue(usize),
}
impl EdnCommand<App> for SceneCommand {
    fn from_edn <'a> (state: &App, head: &EdnItem<&str>, tail: &'a [EdnItem<String>]) -> Self {
        match (head, tail) {
            (Key("add"),     [         ]) => Self::Add,
            (Key("del"),     [a        ]) => Self::Del(0),
            (Key("swap"),    [a, b     ]) => Self::Swap(0, 0),
            (Key("size"),    [a        ]) => Self::SetSize(0),
            (Key("zoom"),    [a,       ]) => Self::SetZoom(0),
            (Key("color"),   [a, b,    ]) => Self::SetColor(0, ItemPalette::random()),
            (Key("enqueue"), [a,       ]) => Self::Enqueue(0),
            _ => panic!(),
        }
    }
}
command!(|self: SceneCommand, state: App|match self { _ => todo!("scene command") });
#[derive(Clone, Debug)] pub enum TrackCommand {
    Add,
    Del(usize),
    Stop(usize),
    Swap(usize, usize),
    SetSize(usize),
    SetZoom(usize),
    SetColor(usize, ItemPalette),
}
impl EdnCommand<App> for TrackCommand {
    fn from_edn <'a> (state: &App, head: &EdnItem<&str>, tail: &'a [EdnItem<String>]) -> Self {
        match (head, tail) {
            (Key("add"),     [         ]) => Self::Add,
            (Key("del"),     [a        ]) => Self::Del(0),
            (Key("stop"),    [a        ]) => Self::Stop(0),
            (Key("swap"),    [a, b     ]) => Self::Swap(0, 0),
            (Key("size"),    [a        ]) => Self::SetSize(0),
            (Key("zoom"),    [a,       ]) => Self::SetZoom(0),
            (Key("color"),   [a, b,    ]) => Self::SetColor(0, ItemPalette::random()),
            _ => panic!(),
        }
    }
}
command!(|self: TrackCommand, state: App|match self { _ => todo!("track command") });
#[derive(Clone, Debug)] pub enum SequencerCommand {
    Compact(bool),
    History(isize),
    Clock(ClockCommand),
    Pool(PoolCommand),
    Editor(MidiEditCommand),
    Enqueue(Option<Arc<RwLock<MidiClip>>>),
}
#[derive(Clone, Debug)] pub enum GrooveboxCommand {
    Compact(bool),
    History(isize),
    Clock(ClockCommand),
    Pool(PoolCommand),
    Editor(MidiEditCommand),
    Enqueue(Option<Arc<RwLock<MidiClip>>>),
    Sampler(SamplerCommand),
}
#[derive(Clone, Debug)] pub enum ArrangerCommand {
    History(isize),
    Color(ItemPalette),
    Clock(ClockCommand),
    Scene(SceneCommand),
    Track(TrackCommand),
    Clip(ClipCommand),
    Select(ArrangerSelection),
    Zoom(usize),
    Pool(PoolCommand),
    Editor(MidiEditCommand),
    StopAll,
    Clear,
}

//command!(|self: SequencerCommand, state: Sequencer|match self {
    //Self::Clock(cmd)     => cmd.delegate(state, Self::Clock)?,
    //Self::Editor(cmd)    => cmd.delegate(&mut state.editor,  Self::Editor)?,
    //Self::Enqueue(clip)  => { state.player.enqueue_next(clip.as_ref()); None },
    //Self::History(delta) => { todo!("undo/redo") },

    //Self::Pool(cmd) => match cmd {
        //// autoselect: automatically load selected clip in editor
        //PoolCommand::Select(_) => {
            //let undo = cmd.delegate(&mut state.pool, Self::Pool)?;
            //state.editor.set_clip(state.pool.clip().as_ref());
            //undo
        //},
        //// update color in all places simultaneously
        //PoolCommand::Clip(PoolCmd::SetColor(index, _)) => {
            //let undo = cmd.delegate(&mut state.pool, Self::Pool)?;
            //state.editor.set_clip(state.pool.clip().as_ref());
            //undo
        //},
        //_ => cmd.delegate(&mut state.pool, Self::Pool)?
    //},
    //Self::Compact(compact) => if state.compact != compact {
        //state.compact = compact;
        //Some(Self::Compact(!compact))
    //} else {
        //None
    //},
//});
//command!(|self: GrooveboxCommand, state: Groovebox|match self {
    //Self::Clock(cmd)     => cmd.delegate(state,              Self::Clock)?,
    //Self::Editor(cmd)    => cmd.delegate(&mut state.editor,  Self::Editor)?,
    //Self::Enqueue(clip)  => { state.player.enqueue_next(clip.as_ref()); None },
    //Self::History(delta) => { todo!("undo/redo") },
    //Self::Sampler(cmd)   => cmd.delegate(&mut state.sampler, Self::Sampler)?,

    //Self::Pool(cmd) => match cmd {
        //// autoselect: automatically load selected clip in editor
        //PoolCommand::Select(_) => {
            //let undo = cmd.delegate(&mut state.pool, Self::Pool)?;
            //state.editor.set_clip(state.pool.clip().as_ref());
            //undo
        //},
        //// update color in all places simultaneously
        //PoolCommand::Clip(PoolCmd::SetColor(index, _)) => {
            //let undo = cmd.delegate(&mut state.pool, Self::Pool)?;
            //state.editor.set_clip(state.pool.clip().as_ref());
            //undo
        //},
        //_ => cmd.delegate(&mut state.pool, Self::Pool)?
    //},
    //Self::Compact(compact) => if state.compact != compact {
        //state.compact = compact;
        //Some(Self::Compact(!compact))
    //} else {
        //None
    //},
//});
//command!(|self: ArrangerCommand, state: Arranger|match self {
    //Self::Clear       => { todo!() },
    //Self::Clip(cmd)   => cmd.delegate(state, Self::Clip)?,
    //Self::Clock(cmd)  => cmd.delegate(state, Self::Clock)?,
    //Self::Editor(cmd) => cmd.delegate(&mut state.editor, Self::Editor)?,
    //Self::History(_)  => { todo!() },
    //Self::Scene(cmd)  => cmd.delegate(state, Self::Scene)?,
    //Self::Select(s)   => { state.selected = s; None },
    //Self::Track(cmd)  => cmd.delegate(state, Self::Track)?,
    //Self::Zoom(_)     => { todo!(); },

    //Self::StopAll => {
        //for track in 0..state.tracks.len() { state.tracks[track].player.enqueue_next(None); }
        //None
    //},
    //Self::Color(palette) => {
        //let old = state.color;
        //state.color = palette;
        //Some(Self::Color(old))
    //},
    //Self::Pool(cmd) => {
        //match cmd {
            //// autoselect: automatically load selected clip in editor
            //PoolCommand::Select(_) => {
                //let undo = cmd.delegate(&mut state.pool, Self::Pool)?;
                //state.editor.set_clip(state.pool.clip().as_ref());
                //undo
            //},
            //// reload clip in editor to update color
            //PoolCommand::Clip(MidiPoolCommand::SetColor(index, _)) => {
                //let undo = cmd.delegate(&mut state.pool, Self::Pool)?;
                //state.editor.set_clip(state.pool.clip().as_ref());
                //undo
            //},
            //_ => cmd.delegate(&mut state.pool, Self::Pool)?
        //}
    //},
//});
//command!(|self: SceneCommand, state: Arranger|match self {
    //Self::Add           => { state.scene_add(None, None)?; None }
    //Self::Del(index) => { state.scene_del(index);       None },
    //Self::SetColor(index, color) => {
        //let old = state.scenes[index].color;
        //state.scenes[index].color = color;
        //Some(Self::SetColor(index, old))
    //},
    //Self::Enqueue(scene) => {
        //for track in 0..state.tracks.len() {
            //state.tracks[track].player.enqueue_next(state.scenes[scene].clips[track].as_ref());
        //}
        //None
    //},
    //_ => None
//});
//command!(|self: TrackCommand, state: Arranger|match self {
    //Self::Add           => { state.track_add(None, None)?; None },
    //Self::Del(index) => { state.track_del(index);       None },
    //Self::Stop(track)   => { state.tracks[track].player.enqueue_next(None); None },
    //Self::SetColor(index, color) => {
        //let old = state.tracks[index].color;
        //state.tracks[index].color = color;
        //Some(Self::SetColor(index, old))
    //},
    //_ => None
//});
//command!(|self: ClipCommand, state: Arranger|match self {
    //Self::Get(track, scene) => { todo!() },
    //Self::Put(track, scene, clip) => {
        //let old = state.scenes[scene].clips[track].clone();
        //state.scenes[scene].clips[track] = clip;
        //Some(Self::Put(track, scene, old))
    //},
    //Self::Enqueue(track, scene) => {
        //state.tracks[track].player.enqueue_next(state.scenes[scene].clips[track].as_ref());
        //None
    //},
    //_ => None
//});
//keymap!(KEYS_SEQUENCER = |state: Sequencer, input: Event| SequencerCommand {
    //// TODO: k: toggle on-screen keyboard
    //ctrl(key(Char('k'))) => { todo!("keyboard") },
    //// Transport: Play/pause
    //key(Char(' ')) => SeqCmd::Clock(if state.clock().is_stopped() { Play(None) } else { Pause(None) }),
    //// Transport: Play from start or rewind to start
    //shift(key(Char(' '))) => SeqCmd::Clock(if state.clock().is_stopped() { Play(Some(0)) } else { Pause(Some(0)) }),
    //// u: undo
    //key(Char('u')) => SeqCmd::History(-1),
    //// Shift-U: redo
    //key(Char('U')) => SeqCmd::History( 1),
    //// Tab: Toggle compact mode
    //key(Tab) => SeqCmd::Compact(!state.compact),
    //// q: Enqueue currently edited clip
    //key(Char('q')) => SeqCmd::Enqueue(state.pool.clip().clone()),
    //// 0: Enqueue clip 0 (stop all)
    //key(Char('0')) => SeqCmd::Enqueue(Some(state.clips()[0].clone())),
    //// e: Toggle between editing currently playing or other clip
    ////key(Char('e'))  => if let Some((_, Some(playing))) = state.player.play_clip() {
        ////let editing  = state.editor.clip().as_ref().map(|p|p.read().unwrap().clone());
        ////let selected = state.pool.clip().clone();
        ////SeqCmd::Editor(Show(Some(if Some(selected.read().unwrap().clone()) != editing {
            ////selected
        ////} else {
            ////playing.clone()
        ////})))
    ////} else {
        ////return None
    ////}
//}, if let Some(command) = MidiEditCommand::input_to_command(&state.editor, input) {
    //SeqCmd::Editor(command)
//} else if let Some(command) = PoolCommand::input_to_command(&state.pool, input) {
    //SeqCmd::Pool(command)
//} else {
    //return None
//});
//keymap!(<'a> KEYS_GROOVEBOX = |state: Groovebox, input: Event| GrooveboxCommand {
    //// Tab: Toggle compact mode
    //key(Tab) => GrvCmd::Compact(!state.compact),
    //// q: Enqueue currently edited clip
    //key(Char('q')) => GrvCmd::Enqueue(state.pool.clip().clone()),
    //// 0: Enqueue clip 0 (stop all)
    //key(Char('0')) => GrvCmd::Enqueue(Some(state.pool.clips()[0].clone())),
    //// TODO: k: toggle on-screen keyboard
    //ctrl(key(Char('k'))) => todo!("keyboard"),
    //// Transport: Play from start or rewind to start
    //ctrl(key(Char(' '))) => GrvCmd::Clock(
        //if state.clock().is_stopped() { Play(Some(0)) } else { Pause(Some(0)) }
    //),
    //// Shift-R: toggle recording
    //shift(key(Char('R'))) => GrvCmd::Sampler(if state.sampler.recording.is_some() {
        //SmplCmd::RecordFinish
    //} else {
        //SmplCmd::RecordBegin(u7::from(state.editor.note_point() as u8))
    //}),
    //// Shift-Del: delete sample
    //shift(key(Delete)) => GrvCmd::Sampler(
        //SmplCmd::SetSample(u7::from(state.editor.note_point() as u8), None)
    //),
    //// e: Toggle between editing currently playing or other clip
    ////shift(key(Char('e'))) => if let Some((_, Some(playing))) = state.player.play_clip() {
        ////let editing  = state.editor.clip().as_ref().map(|p|p.read().unwrap().clone());
        ////let selected = state.pool.clip().clone().map(|s|s.read().unwrap().clone());
        ////GrvCmd::Editor(Show(if selected != editing {
            ////selected
        ////} else {
            ////Some(playing.clone())
        ////}))
    ////} else {
        ////return None
    ////},
//}, if let Some(command) = MidiEditCommand::input_to_command(&state.editor, input) {
    //GrvCmd::Editor(command)
//} else if let Some(command) = PoolCommand::input_to_command(&state.pool, input) {
    //GrvCmd::Pool(command)
//} else {
    //return None
//});
//keymap!(KEYS_ARRANGER = |state: Arranger, input: Event| ArrangerCommand {
    //key(Char('u'))        => ArrCmd::History(-1),
    //key(Char('U'))        => ArrCmd::History(1),
    //// TODO: k: toggle on-screen keyboard
    //ctrl(key(Char('k')))  => { todo!("keyboard") },
    //// Transport: Play/pause
    //key(Char(' '))        => ArrCmd::Clock(if state.clock().is_stopped() { Play(None) } else { Pause(None) }),
    //// Transport: Play from start or rewind to start
    //shift(key(Char(' '))) => ArrCmd::Clock(if state.clock().is_stopped() { Play(Some(0)) } else { Pause(Some(0)) }),
    //key(Char('e'))        => ArrCmd::Editor(MidiEditCommand::Show(state.pool.clip().clone())),
    //ctrl(key(Char('a')))  => ArrCmd::Scene(SceneCommand::Add),
    //ctrl(key(Char('A')))  => return None,//ArrCmd::Scene(SceneCommand::Add),
    //ctrl(key(Char('t')))  => ArrCmd::Track(TrackCommand::Add),
    //// Tab: Toggle visibility of clip pool column
    //key(Tab)              => ArrCmd::Pool(PoolCommand::Show(!state.pool.visible)),
//}, {
    //use ArrangerSelection    as Selected;
    //use SceneCommand as Scene;
    //use TrackCommand as Track;
    //use ClipCommand  as Clip;
    //let t_len = state.tracks.len();
    //let s_len = state.scenes.len();
    //match state.selected {
        //Selected::Clip(t, s) => clip_keymap(state, input, t, s),
        //Selected::Scene(s)   => scene_keymap(state, input, s),
        //Selected::Track(t)   => track_keymap(state, input, t),
        //Selected::Mix        => match input {

            //kpat!(Delete)    => Some(ArrCmd::Clear),
            //kpat!(Char('0')) => Some(ArrCmd::StopAll),
            //kpat!(Char('c')) => Some(ArrCmd::Color(ItemPalette::random())),

            //kpat!(Up)    => return None,
            //kpat!(Down)  => Some(ArrCmd::Select(Selected::Scene(0))),
            //kpat!(Left)  => return None,
            //kpat!(Right) => Some(ArrCmd::Select(Selected::Track(0))),

            //_ => None
        //},
    //}
//}.or_else(||if let Some(command) = MidiEditCommand::input_to_command(&state.editor, input) {
    //Some(ArrCmd::Editor(command))
//} else if let Some(command) = PoolCommand::input_to_command(&state.pool, input) {
    //Some(ArrCmd::Pool(command))
//} else {
    //None
//})?);

//fn clip_keymap (state: &Arranger, input: &Event, t: usize, s: usize) -> Option<ArrangerCommand> {
    //use ArrangerSelection    as Selected;
    //use SceneCommand as Scene;
    //use TrackCommand as Track;
    //use ClipCommand  as Clip;
    //let t_len = state.tracks.len();
    //let s_len = state.scenes.len();
    //Some(match input {

        //kpat!(Char('g')) => ArrCmd::Pool(PoolCommand::Select(0)),
        //kpat!(Char('q')) => ArrCmd::Clip(Clip::Enqueue(t, s)),
        //kpat!(Char('l')) => ArrCmd::Clip(Clip::SetLoop(t, s, false)),

        //kpat!(Enter)     => if state.scenes[s].clips[t].is_none() {
            //// FIXME: get this clip from the pool (autoregister via intmut)
            //let (_, clip) = state.add_clip();
            //ArrCmd::Clip(Clip::Put(t, s, Some(clip)))
        //} else {
            //return None
        //},
        //kpat!(Delete)    => ArrCmd::Clip(Clip::Put(t, s, None)),
        //kpat!(Char('p')) => ArrCmd::Clip(Clip::Put(t, s, state.pool.clip().clone())),
        //kpat!(Char(',')) => ArrCmd::Clip(Clip::Put(t, s, None)),
        //kpat!(Char('.')) => ArrCmd::Clip(Clip::Put(t, s, None)),
        //kpat!(Char('<')) => ArrCmd::Clip(Clip::Put(t, s, None)),
        //kpat!(Char('>')) => ArrCmd::Clip(Clip::Put(t, s, None)),

        //kpat!(Up)    => ArrCmd::Select(if s > 0 { Selected::Clip(t, s - 1) } else { Selected::Track(t) }),
        //kpat!(Down)  => ArrCmd::Select(Selected::Clip(t, (s + 1).min(s_len.saturating_sub(1)))),
        //kpat!(Left)  => ArrCmd::Select(if t > 0 { Selected::Clip(t - 1, s) } else { Selected::Scene(s) }),
        //kpat!(Right) => ArrCmd::Select(Selected::Clip((t + 1).min(t_len.saturating_sub(1)), s)),

        //_ => return None
    //})
//}
//fn scene_keymap (state: &Arranger, input: &Event, s: usize) -> Option<ArrangerCommand> {
    //use ArrangerSelection as Selected;
    //use SceneCommand as Scene;
    //use TrackCommand as Track;
    //use ClipCommand  as Clip;
    //let t_len = state.tracks.len();
    //let s_len = state.scenes.len();
    //Some(match input {

        //kpat!(Char(',')) => ArrCmd::Scene(Scene::Swap(s, s - 1)),
        //kpat!(Char('.')) => ArrCmd::Scene(Scene::Swap(s, s + 1)),
        //kpat!(Char('<')) => ArrCmd::Scene(Scene::Swap(s, s - 1)),
        //kpat!(Char('>')) => ArrCmd::Scene(Scene::Swap(s, s + 1)),
        //kpat!(Char('q')) => ArrCmd::Scene(Scene::Enqueue(s)),
        //kpat!(Delete)    => ArrCmd::Scene(Scene::Del(s)),
        //kpat!(Char('c')) => ArrCmd::Scene(Scene::SetColor(s, ItemPalette::random())),

        //kpat!(Up)    => ArrCmd::Select(if s > 0 { Selected::Scene(s - 1) } else { Selected::Mix }),
        //kpat!(Down)  => ArrCmd::Select(Selected::Scene((s + 1).min(s_len.saturating_sub(1)))),
        //kpat!(Left)  => return None,
        //kpat!(Right) => ArrCmd::Select(Selected::Clip(0, s)),

        //_ => return None
    //})
//}
//fn track_keymap (state: &Arranger, input: &Event, t: usize) -> Option<ArrangerCommand> {
    //use ArrangerSelection as Selected;
    //use SceneCommand as Scene;
    //use TrackCommand as Track;
    //use ClipCommand  as Clip;
    //let t_len = state.tracks.len();
    //let s_len = state.scenes.len();
    //Some(match input {

        //kpat!(Char(',')) => ArrCmd::Track(Track::Swap(t, t - 1)),
        //kpat!(Char('.')) => ArrCmd::Track(Track::Swap(t, t + 1)),
        //kpat!(Char('<')) => ArrCmd::Track(Track::Swap(t, t - 1)),
        //kpat!(Char('>')) => ArrCmd::Track(Track::Swap(t, t + 1)),
        //kpat!(Delete)    => ArrCmd::Track(Track::Del(t)),
        //kpat!(Char('c')) => ArrCmd::Track(Track::SetColor(t, ItemPalette::random())),

        //kpat!(Up)    => return None,
        //kpat!(Down)  => ArrCmd::Select(Selected::Clip(t, 0)),
        //kpat!(Left)  => ArrCmd::Select(if t > 0 { Selected::Track(t - 1) } else { Selected::Mix }),
        //kpat!(Right) => ArrCmd::Select(Selected::Track((t + 1).min(t_len.saturating_sub(1)))),

        //_ => return None
    //})
//}
