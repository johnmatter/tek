use crate::*;
pub const KEYS_APP:   &str = include_str!("keys.edn");
pub const KEYS_CLIP:  &str = include_str!("keys_clip.edn");
pub const KEYS_TRACK: &str = include_str!("keys_track.edn");
pub const KEYS_SCENE: &str = include_str!("keys_scene.edn");
pub const KEYS_MIX:   &str = include_str!("keys_mix.edn");
pub struct Keymaps {
}
handle!(TuiIn: |self: Tek, input|Ok({
    // If editing, editor keys take priority
    if self.is_editing() {
        if self.editor.handle(input)? == Some(true) {
            return Ok(Some(true))
        }
    }
    // Handle from root keymap
    if let Some(command) = self.keys.command::<_, TekCommand, _>(self, input) {
        if let Some(undo) = command.execute(self)? { self.history.push(undo); }
        return Ok(Some(true))
    }
    // Handle from selection-dependent keymaps
    if let Some(command) = match self.selected() {
        Selection::Clip(_, _) => self.keys_clip,
        Selection::Track(_)   => self.keys_track,
        Selection::Scene(_)   => self.keys_scene,
        Selection::Mix        => self.keys_mix,
    }.command::<_, TekCommand, _>(self, input) {
        if let Some(undo) = command.execute(self)? { self.history.push(undo); }
        return Ok(Some(true))
    }
    None
}));
#[derive(Clone, Debug)] pub enum TekCommand {
    Clip(ClipCommand),
    Clock(ClockCommand),
    Color(ItemPalette),
    Edit(Option<bool>),
    Editor(MidiEditCommand),
    Enqueue(Option<Arc<RwLock<MidiClip>>>),
    History(isize),
    Input(InputCommand),
    Output(OutputCommand),
    Pool(PoolCommand),
    Sampler(SamplerCommand),
    Scene(SceneCommand),
    Select(Selection),
    StopAll,
    Track(TrackCommand),
    Zoom(Option<usize>),
}
atom_command!(TekCommand: |app: Tek| {
    ("stop"    [] Some(Self::StopAll))
    ("undo"    [d: usize] Some(Self::History(-(d.unwrap_or(0)as isize))))
    ("redo"    [d: usize] Some(Self::History(d.unwrap_or(0) as isize)))
    ("zoom"    [z: usize] Some(Self::Zoom(z)))
    ("edit"    [] Some(Self::Edit(None)))
    ("edit"    [c: bool] Some(Self::Edit(c)))
    ("color"   [c: Color] Some(Self::Color(c.map(ItemPalette::from).unwrap_or_default())))
    ("enqueue" [c: Arc<RwLock<MidiClip>>] Some(Self::Enqueue(c)))
    ("clip"    [,..a] ClipCommand::try_from_expr(app, a).map(Self::Clip))
    ("clock"   [,..a] ClockCommand::try_from_expr(app.clock(), a).map(Self::Clock))
    ("editor"  [,..a] MidiEditCommand::try_from_expr(app.editor.as_ref().expect("no editor"), a).map(Self::Editor))
    ("pool"    [,..a] PoolCommand::try_from_expr(app.pool.as_ref().expect("no pool"), a).map(Self::Pool))
    //("sampler" [,..a] Self::Sampler( //SamplerCommand::try_from_expr(app.sampler().as_ref().expect("no sampler"), a).expect("invalid command")))
    ("scene"   [,..a] SceneCommand::try_from_expr(app, a).map(Self::Scene))
    ("track"   [,..a] TrackCommand::try_from_expr(app, a).map(Self::Track))
    ("input"   [,..a] InputCommand::try_from_expr(app, a).map(Self::Input))
    ("output"  [,..a] OutputCommand::try_from_expr(app, a).map(Self::Output))
    ("select"  [t: Selection] Some(t.map(Self::Select).expect("no selection")))
    ("select"  [t: usize, s: usize] Some(match (t.expect("no track"), s.expect("no scene")) {
        (0, 0) => Self::Select(Selection::Mix),
        (t, 0) => Self::Select(Selection::Track(t)),
        (0, s) => Self::Select(Selection::Scene(s)),
        (t, s) => Self::Select(Selection::Clip(t, s)),
    }))
});
command!(|self: TekCommand, app: Tek|match self {
    Self::Zoom(_) => { println!("\n\rtodo: global zoom"); None },
    Self::History(delta) => { println!("\n\rtodo: undo/redo"); None },
    Self::Select(s) => {
        app.selected = s;
        // autoedit: load focused clip in editor.
        if let Some(ref mut editor) = app.editor {
            editor.set_clip(match app.selected {
                Selection::Clip(t, s) if let Some(Some(Some(clip))) = app
                    .scenes.get(s).map(|s|s.clips.get(t)) => Some(clip),
                _ => None
            });
        }
        None
    },
    Self::Edit(value) => {
        if let Some(value) = value {
            if app.is_editing() != value {
                app.editing.store(value, Relaxed);
            }
        } else {
            app.editing.store(!app.is_editing(), Relaxed);
        };
        // autocreate: create new clip from pool when entering empty cell
        if let Some(ref pool) = app.pool {
            if app.is_editing() {
                if let Selection::Clip(t, s) = app.selected {
                    if let Some(scene) = app.scenes.get_mut(s.saturating_sub(1)) {
                        if let Some(slot) = scene.clips.get_mut(t.saturating_sub(1)) {
                            if slot.is_none() {
                                let (index, mut clip) = pool.add_new_clip();
                                // autocolor: new clip colors from scene and track color
                                clip.write().unwrap().color = ItemColor::random_near(
                                    app.tracks[t.saturating_sub(1)].color.base.mix(
                                        scene.color.base,
                                        0.5
                                    ),
                                    0.2
                                ).into();
                                if let Some(ref mut editor) = app.editor {
                                    editor.set_clip(Some(&clip));
                                }
                                *slot = Some(clip);
                            }
                        }
                    }
                }
            }
        }
        None
    },
    Self::Clock(cmd)  => cmd.delegate(app, Self::Clock)?,
    Self::Scene(cmd)  => cmd.delegate(app, Self::Scene)?,
    Self::Track(cmd)  => cmd.delegate(app, Self::Track)?,
    Self::Input(cmd)  => cmd.delegate(app, Self::Input)?,
    Self::Output(cmd) => cmd.delegate(app, Self::Output)?,
    Self::Clip(cmd)   => cmd.delegate(app, Self::Clip)?,
    Self::Editor(cmd) => app.editor.as_mut()
        .map(|editor|cmd.delegate(editor, Self::Editor)).transpose()?.flatten(),
    //Self::Sampler(cmd) => app.sampler.as_mut()
        //.map(|sampler|cmd.delegate(sampler, Self::Sampler)).transpose()?.flatten(),
    //Self::Enqueue(clip) => app.player.as_mut()
        //.map(|player|{player.enqueue_next(clip.as_ref());None}).flatten(),
    Self::Color(palette) => {
        use Selection::*;
        Some(Self::Color(match app.selected {
            Mix => {
                let old = app.color;
                app.color = palette;
                old
            },
            Track(t) => {
                let t = t.saturating_sub(1);
                let old = app.tracks[t].color;
                app.tracks[t].color = palette;
                old
            }
            Scene(s) => {
                let s = s.saturating_sub(1);
                let old = app.scenes[s].color;
                app.scenes[s].color = palette;
                old
            }
            Clip(t, s) => {
                let t = t.saturating_sub(1);
                let s = s.saturating_sub(1);
                if let Some(ref clip) = app.scenes[s].clips[t] {
                    let mut clip = clip.write().unwrap();
                    let old = clip.color;
                    clip.color = palette;
                    old
                } else {
                    return Ok(None)
                }
            }
        }))
    },
    Self::StopAll => {
        for track in 0..app.tracks.len(){app.tracks[track].player.enqueue_next(None);}
        None
    },
    Self::Pool(cmd) => if let Some(pool) = app.pool.as_mut() {
        let undo = cmd.clone().delegate(pool, Self::Pool)?;
        if let Some(editor) = app.editor.as_mut() {
            match cmd {
                // autoselect: automatically load selected clip in editor
                // autocolor:  update color in all places simultaneously
                PoolCommand::Select(_) | PoolCommand::Clip(PoolClipCommand::SetColor(_, _)) =>
                    editor.set_clip(pool.clip().as_ref()),
                _ => {}
            }
        };
        undo
    } else {
        None
    },
    _ => todo!("{self:?}")
});
#[derive(Clone, Debug)] pub enum InputCommand { Add }
atom_command!(InputCommand: |app: Tek| {
    ("add" [] Some(Self::Add))
});
command!(|self: InputCommand, app: Tek|match self {
    Self::Add => {
        app.midi_ins.push(JackMidiIn::new(&app.jack, &format!("M/{}", app.midi_ins.len()), &[])?);
        None
    },
});
#[derive(Clone, Debug)] pub enum OutputCommand { Add }
atom_command!(OutputCommand: |app: Tek| {
    ("add" [] Some(Self::Add))
});
command!(|self: OutputCommand, app: Tek|match self {
    Self::Add => {
        app.midi_outs.push(JackMidiOut::new(&app.jack, &format!("{}/M", app.midi_outs.len()), &[])?);
        None
    },
});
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
    ("color" [a: usize] Some(Self::SetColor(a.unwrap().saturating_sub(1), ItemPalette::random())))
    ("del"   [a: usize] Some(Self::Del(a.unwrap().saturating_sub(1))))
    ("stop"  [a: usize] Some(Self::Stop(a.unwrap().saturating_sub(1))))
    ("swap"  [a: usize, b: usize] Some(Self::Swap(a.unwrap(), b.unwrap())))
    ("play"  [] Some(Self::TogglePlay))
    ("solo"  [] Some(Self::ToggleSolo))
    ("rec"   [] Some(Self::ToggleRecord))
    ("mon"   [] Some(Self::ToggleMonitor))
});
command!(|self: TrackCommand, app: Tek|match self {
    Self::Add => {
        use Selection::*;
        let index = app.track_add(None, None, &[], &[])?.0 + 1;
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
    ("color" [a: usize] Some(Self::SetColor(a.unwrap().saturating_sub(1), ItemPalette::random())))
    ("enqueue" [a: usize] Some(Self::Enqueue(a.unwrap().saturating_sub(1))))
    ("swap" [a: usize, b: usize] Some(Self::Swap(a.unwrap(), b.unwrap())))
});
command!(|self: SceneCommand, app: Tek|match self {
    Self::Add => {
        use Selection::*;
        let index = app.scene_add(None, None)?.0 + 1;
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
#[derive(Clone, Debug)] pub enum ClipCommand {
    Get(usize, usize),
    Put(usize, usize, Option<Arc<RwLock<MidiClip>>>),
    Enqueue(usize, usize),
    Edit(Option<Arc<RwLock<MidiClip>>>),
    SetLoop(usize, usize, bool),
    SetColor(usize, usize, ItemPalette),
}
atom_command!(ClipCommand: |app: Tek| {
    ("get" [a: usize ,b: usize] Some(Self::Get(a.unwrap().saturating_sub(1), b.unwrap().saturating_sub(1))))
    ("put" [a: usize, b: usize, c: Option<Arc<RwLock<MidiClip>>>] Some(Self::Put(a.unwrap().saturating_sub(1), b.unwrap().saturating_sub(1), c.unwrap())))
    ("enqueue" [a: usize, b: usize] Some(Self::Enqueue(a.unwrap().saturating_sub(1), b.unwrap().saturating_sub(1))))
    ("edit" [a: Option<Arc<RwLock<MidiClip>>>] Some(Self::Edit(a.unwrap())))
    ("loop" [a: usize, b: usize, c: bool] Some(Self::SetLoop(a.unwrap().saturating_sub(1), b.unwrap().saturating_sub(1), c.unwrap())))
    ("color" [a: usize, b: usize] Some(Self::SetColor(a.unwrap().saturating_sub(1), b.unwrap().saturating_sub(1), ItemPalette::random())))
});
command!(|self: ClipCommand,  app: Tek|match self {
    Self::Get(track, scene) => { todo!() },
    Self::Put(track, scene, clip) => {
        let old = app.scenes[scene].clips[track].clone();
        app.scenes[scene].clips[track] = clip;
        Some(Self::Put(track, scene, old))
    },
    Self::Enqueue(track, scene) => {
        app.tracks[track].player.enqueue_next(app.scenes[scene].clips[track].as_ref());
        None
    },
    _ => None
});
