use crate::*;

type MaybeClip = Option<Arc<RwLock<MidiClip>>>;

macro_rules! ns { ($C:ty, $s:expr, $a:expr, $W:expr) => { <$C>::try_from_expr($s, $a).map($W) } }
macro_rules! cmd { ($cmd:expr) => {{ $cmd; None }}; }
macro_rules! cmd_todo { ($msg:literal) => {{ println!($msg); None }}; }

view!(TuiOut: |self: Tek| self.size.of(View(self, self.view)); {
    ":nil"           => Box::new("nil"),
    ":modal"         => self.view_modal(),
    ":status"        => self.view_status(),
    ":transport"     => self.view_transport(),
    ":arranger"      => self.view_arranger(),
    ":pool"          => self.view_pool(),
    ":editor"        => self.editor().map(|e|Bsp::n(Bsp::e(e.clip_status(), e.edit_status()), e)),
    ":samples-keys"  => self.sampler().map(|s|s.view_list(false, self.editor().unwrap())),
    ":samples-grid"  => self.sampler().map(|s|s.view_grid()),
    ":sample-viewer" => self.sampler().map(|s|s.view_sample(self.editor().unwrap().note_pos())),
});

expose!([self: Tek]
    ([bool])
    ([isize])
    ([Color])
    ([Arc<RwLock<MidiClip>>])
    ([u7] (":pitch" (self.editor().map(|e|e.note_pos()).unwrap() as u8).into()))
    ([u16] (":w-sidebar" self.w_sidebar()))
    ([usize] (":scene-last" self.scenes.len())
             (":track-last" self.tracks.len()))
    ([Option<usize>] (":scene" self.selected.scene())
                     (":track" self.selected.track()))
    ([MaybeClip]
        (":clip" match self.selected {
            Selection::Clip(t, s) => self.scenes[s].clips[t].clone(),
            _ => None
        }))
    ([Selection]
        (":scene-next" self.selected.scene_next(self.scenes.len()))
        (":scene-prev" self.selected.scene_prev())
        (":track-next" self.selected.track_next(self.tracks.len()))
        (":track-prev" self.selected.track_prev())));

impose!([app: Tek]
    (TekCommand:
        ("menu"    [] Some(Self::ToggleMenu))
        ("help"    [] Some(Self::ToggleHelp))
        ("stop"    [] Some(Self::StopAll))
        ("undo"    [d: usize] Some(Self::History(-(d.unwrap_or(0) as isize))))
        ("redo"    [d: usize] Some(Self::History(d.unwrap_or(0) as isize)))
        ("zoom"    [z: usize] Some(Self::Zoom(z)))
        ("edit"    [] Some(Self::Edit(None)))
        ("edit"    [c: bool] Some(Self::Edit(c)))
        ("color"   [] Some(Self::Color(ItemTheme::random())))
        ("color"   [c: Color] Some(Self::Color(c.map(ItemTheme::from).expect("no color"))))
        ("enqueue" [c: Arc<RwLock<MidiClip>>] Some(Self::Enqueue(c)))
        ("launch"  [] Some(Self::Launch))
        ("select"  [t: Selection] Some(t.map(Self::Select).expect("no selection")))
        ("clock"   [,..a] ns!(ClockCommand,  app.clock(), a, Self::Clock))
        ("scene"   [,..a] ns!(SceneCommand,  app, a, Self::Scene))
        ("track"   [,..a] ns!(TrackCommand,  app, a, Self::Track))
        ("input"   [,..a] ns!(InputCommand,  app, a, Self::Input))
        ("output"  [,..a] ns!(OutputCommand, app, a, Self::Output))
        ("clip"    [,..a] ns!(ClipCommand,   app, a, Self::Clip))
        ("pool"    [,..a] app.pool.as_ref().map(|p|ns!(PoolCommand, p, a, Self::Pool)).flatten())
        ("editor"  [,..a] app.editor().map(|e|ns!(MidiEditCommand, e, a, Self::Editor)).flatten())
        ("sampler" [,..a] app.sampler().map(|s|ns!(SamplerCommand, s, a, Self::Sampler)).flatten())
        ("select"  [t: usize, s: usize] Some(match (t.expect("no track"), s.expect("no scene")) {
            (0, 0) => Self::Select(Selection::Mix),
            (t, 0) => Self::Select(Selection::Track(t)),
            (0, s) => Self::Select(Selection::Scene(s)),
            (t, s) => Self::Select(Selection::Clip(t, s)) })))
    (ClipCommand:
        ("edit"    [a: MaybeClip] Some(Self::Edit(a.unwrap())))
        ("color"   [a: usize, b: usize] Some(Self::SetColor(a.unwrap(), b.unwrap(), ItemTheme::random())))
        ("enqueue" [a: usize, b: usize] Some(Self::Enqueue(a.unwrap(), b.unwrap())))
        ("get"     [a: usize, b: usize] Some(Self::Get(a.unwrap(), b.unwrap())))
        ("loop"    [a: usize, b: usize, c: bool] Some(Self::SetLoop(a.unwrap(), b.unwrap(), c.unwrap())))
        ("put"     [a: usize, b: usize, c: MaybeClip] Some(Self::Put(a.unwrap(), b.unwrap(), c.unwrap()))))

    (InputCommand:
        ("add" [] Some(Self::Add)))

    (OutputCommand:
        ("add" [] Some(Self::Add)))

    (SceneCommand:
        ("add"     []                   Some(Self::Add))
        ("del"     [a: usize]           Some(Self::Del(0)))
        ("zoom"    [a: usize]           Some(Self::SetZoom(a.unwrap())))
        ("color"   [a: usize]           Some(Self::SetColor(a.unwrap(), ItemTheme::G[128])))
        ("enqueue" [a: usize]           Some(Self::Enqueue(a.unwrap())))
        ("swap"    [a: usize, b: usize] Some(Self::Swap(a.unwrap(), b.unwrap()))))

    (TrackCommand:
        ("add"   []                   Some(Self::Add))
        ("size"  [a: usize]           Some(Self::SetSize(a.unwrap())))
        ("zoom"  [a: usize]           Some(Self::SetZoom(a.unwrap())))
        ("color" [a: usize]           Some(Self::SetColor(a.unwrap(), ItemTheme::random())))
        ("del"   [a: usize]           Some(Self::Del(a.unwrap())))
        ("stop"  [a: usize]           Some(Self::Stop(a.unwrap())))
        ("swap"  [a: usize, b: usize] Some(Self::Swap(a.unwrap(), b.unwrap())))
        ("play"  []                   Some(Self::TogglePlay))
        ("solo"  []                   Some(Self::ToggleSolo))
        ("rec"   []                   Some(Self::ToggleRec))
        ("mon"   []                   Some(Self::ToggleMon))));

defcom!([self, app: Tek]

    (TekCommand
        (Sampler    [cmd: SamplerCommand]  cmd_todo!("\n\rtodo: sampler {cmd:?}"))
        (Scene      [cmd: SceneCommand]    cmd.delegate(app, Self::Scene)?)
        (Track      [cmd: TrackCommand]    cmd.delegate(app, Self::Track)?)
        (Output     [cmd: OutputCommand]   cmd.delegate(app, Self::Output)?)
        (Input      [cmd: InputCommand]    cmd.delegate(app, Self::Input)?)
        (Clip       [cmd: ClipCommand]     cmd.delegate(app, Self::Clip)?)
        (Clock      [cmd: ClockCommand]    cmd.delegate(app, Self::Clock)?)
        (Editor     [cmd: MidiEditCommand] delegate_to_editor(app, cmd)?)
        (Pool       [cmd: PoolCommand]     delegate_to_pool(app, cmd)?)
        (ToggleHelp [] cmd!({ app.modal = match app.modal { Some(Modal::Help) => None, _ => Some(Modal::Help) }}))
        (ToggleMenu [] cmd!({ app.modal = match app.modal { Some(Modal::Menu) => None, _ => Some(Modal::Menu) }}))
        (Color      [p: ItemTheme]         app.set_color(Some(p)).map(Self::Color))
        (Enqueue    [c: MaybeClip]         cmd_todo!("\n\rtodo: enqueue {c:?}"))
        (History    [d: isize]             cmd_todo!("\n\rtodo: history {d:?}"))
        (Zoom       [z: Option<usize>]     cmd_todo!("\n\rtodo: zoom {z:?}"))
        (Edit       [value: Option<bool>]  cmd!(app.toggle_editor(value)))
        (Launch     []                     cmd!(app.launch()))
        (Select     [s: Selection]         cmd!(app.select(s)))
        (StopAll    []                     cmd!(app.stop_all())))

    (InputCommand
        (Add [] cmd!(app.add_midi_in()?)))

    (OutputCommand
        (Add [] cmd!(app.add_midi_out()?)))

    (TrackCommand
        (TogglePlay []                       Some(Self::TogglePlay))
        (ToggleSolo []                       Some(Self::ToggleSolo))
        (SetSize    [t: usize]               cmd_todo!("\n\rtodo: {self:?}"))
        (SetZoom    [z: usize]               cmd_todo!("\n\rtodo: {self:?}"))
        (Swap       [a: usize, b: usize]     cmd_todo!("\n\rtodo: {self:?}"))
        (Del        [index: usize]           cmd!(app.track_del(index)))
        (Stop       [index: usize]           cmd!(app.tracks[index].player.enqueue_next(None)))
        (Add        []                       Some(Self::Del(app.track_add_focus()?)))
        (SetColor   [i: usize, c: ItemTheme] Some(Self::SetColor(i, app.track_set_color(i, c))))
        (ToggleRec  [] { app.track_toggle_record();  Some(Self::ToggleRec)  })
        (ToggleMon  [] { app.track_toggle_monitor(); Some(Self::ToggleMon) }))

    (SceneCommand
        (Swap     [a: usize, b: usize]     cmd_todo!("\n\rtodo: {self:?}"))
        (SetSize  [index: usize]           cmd_todo!("\n\rtodo: {self:?}"))
        (SetZoom  [zoom: usize]            cmd_todo!("\n\rtodo: {self:?}"))
        (Enqueue  [scene: usize]           cmd!(app.scene_enqueue(scene)))
        (Del      [index: usize]           cmd!(app.scene_del(index)))
        (Add      []                       Some(Self::Del(app.scene_add_focus()?)))
        (SetColor [i: usize, c: ItemTheme] Some(Self::SetColor(i, app.scene_set_color(i, c)))))

    (ClipCommand
        (Get      [a: usize, b: usize]          cmd_todo!("\n\rtodo: clip: get: {a} {b}"))
        (Edit     [clip: MaybeClip]             cmd_todo!("\n\rtodo: clip: edit: {clip:?}"))
        (SetLoop  [t: usize, s: usize, l: bool] cmd_todo!("\n\rtodo: {self:?}"))
        (Put      [t: usize, s: usize, c: MaybeClip]
            Some(Self::Put(t, s, app.clip_put(t, s, c))))
        (Enqueue  [t: usize, s: usize]
            cmd!(app.tracks[t].player.enqueue_next(app.scenes[s].clips[t].as_ref())))
        (SetColor [t: usize, s: usize, c: ItemTheme]
            app.clip_set_color(t, s, c).map(|o|Self::SetColor(t, s, o)))));

fn delegate_to_editor (app: &mut Tek, cmd: MidiEditCommand) -> Perhaps<TekCommand> {
    Ok(app.editor.as_mut().map(|editor|cmd.delegate(editor, TekCommand::Editor))
        .transpose()?
        .flatten())
}

fn delegate_to_pool (app: &mut Tek, cmd: PoolCommand) -> Perhaps<TekCommand> {
    Ok(if let Some(pool) = app.pool.as_mut() {
        let undo = cmd.clone().delegate(pool, TekCommand::Pool)?;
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
    })
}
