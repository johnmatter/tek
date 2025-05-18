use crate::*;
use std::path::PathBuf;
type MaybeClip = Option<Arc<RwLock<MidiClip>>>;
macro_rules! ns { ($C:ty, $s:expr, $a:expr, $W:expr) => { <$C>::try_from_expr($s, $a).map($W) } }
macro_rules! cmd { ($cmd:expr) => {{ $cmd; None }}; }
macro_rules! cmd_todo { ($msg:literal) => {{ println!($msg); None }}; }
handle!(TuiIn: |self: App, input|self.handle_tui_key_with_history(input));
impl App {
    fn handle_tui_key_with_history (&mut self, input: &TuiIn) -> Perhaps<bool> {
        Ok(if let Some(command) = self.config.keys.keybind_resolve(self, input)? {
            // FIXME failed commands not persisted in undo history
            let undo = command.clone().execute(self)?;
            self.history.push((command, undo));
            Some(true)
        } else {
            None
        })
    }
}
#[tengri_proc::command(App)]
impl AppCommand {
    fn toggle_editor (app: &mut App, value: bool) -> Perhaps<Self> {
        app.toggle_editor(Some(value));
        Ok(None)
    }
    fn editor (app: &mut App, command: MidiEditCommand) -> Perhaps<Self> {
        Ok(if let Some(editor) = app.editor_mut() {
            let undo = command.clone().delegate(editor, |command|AppCommand::Editor{command})?;
            // update linked sampler after editor action
            app.project.sampler_mut().map(|sampler|match command {
                // autoselect: automatically select sample in sampler
                MidiEditCommand::SetNotePos { pos } => { sampler.set_note_pos(pos); },
                _ => {}
            });
            undo
        } else {
            None
        })
    }
    fn dialog (app: &mut App, command: DialogCommand) -> Perhaps<Self> {
        panic!("dialog");
        Ok(command.delegate(&mut app.dialog, |command|Self::Dialog{command})?)
    }
    fn project (app: &mut App, command: ArrangementCommand) -> Perhaps<Self> {
        Ok(command.delegate(&mut app.project, |command|Self::Project{command})?)
    }
    fn clock (app: &mut App, command: ClockCommand) -> Perhaps<Self> {
        Ok(command.execute(app.clock_mut())?.map(|command|Self::Clock{command}))
    }
    fn sampler (app: &mut App, command: SamplerCommand) -> Perhaps<Self> {
        Ok(app.project.sampler_mut()
            .map(|s|command.delegate(s, |command|Self::Sampler{command}))
            .transpose()?
            .flatten())
    }
    fn pool (app: &mut App, command: PoolCommand) -> Perhaps<Self> {
        let undo = command.clone().delegate(&mut app.pool, |command|AppCommand::Pool{command})?;
        // update linked editor after pool action
        match command {
            // autoselect: automatically load selected clip in editor
            PoolCommand::Select { .. } |
            // autocolor: update color in all places simultaneously
            PoolCommand::Clip { command: PoolClipCommand::SetColor { .. } } => {
                let clip = app.pool.clip().clone();
                app.editor_mut().map(|editor|editor.set_clip(clip.as_ref()))
            },
            _ => None
        };
        Ok(undo)
    }
    fn enqueue (app: &mut App, clip: Option<Arc<RwLock<MidiClip>>>) -> Perhaps<Self> {
        todo!()
    }
    fn history (app: &mut App, delta: isize) -> Perhaps<Self> {
        todo!()
    }
    fn zoom (app: &mut App, zoom: usize) -> Perhaps<Self> {
        todo!()
    }
    fn select (app: &mut App, selection: Selection) -> Perhaps<Self> {
        *app.project.selection_mut() = selection;
        //todo!
        //if let Some(ref mut editor) = app.editor_mut() {
            //editor.set_clip(match selection {
                //Selection::TrackClip { track, scene } if let Some(Some(Some(clip))) = app
                    //.project
                    //.scenes.get(scene)
                    //.map(|s|s.clips.get(track))
                //=>
                    //Some(clip),
                //_ =>
                    //None
            //});
        //}
        Ok(None)
        //("select"  [t: usize, s: usize] Some(match (t.expect("no track"), s.expect("no scene")) {
            //(0, 0) => Self::Select(Selection::Mix),
            //(t, 0) => Self::Select(Selection::Track(t)),
            //(0, s) => Self::Select(Selection::Scene(s)),
            //(t, s) => Self::Select(Selection::TrackClip { track: t, scene: s }) })))
        // autoedit: load focused clip in editor.
    }
    fn stop_all (app: &mut App) -> Perhaps<Self> {
        app.tracks_stop_all();
        Ok(None)
    }
    //fn color (app: &mut App, theme: ItemTheme) -> Perhaps<Self> {
        //Ok(app.set_color(Some(theme)).map(|theme|Self::Color{theme}))
    //}
    //fn launch (app: &mut App) -> Perhaps<Self> {
        //app.project.launch();
        //Ok(None)
    //}
}

dsl!(ClockCommand:       |self: App, iter|self.clock().take(iter));
dsl!(MidiEditCommand:    |self: App, iter|Ok(self.editor().map(|x|x.take(iter)).transpose()?.flatten()));
dsl!(PoolCommand:        |self: App, iter|self.pool.take(iter));
dsl!(SamplerCommand:     |self: App, iter|Ok(self.project.sampler().map(|x|x.take(iter)).transpose()?.flatten()));
dsl!(ArrangementCommand: |self: App, iter|self.project.take(iter));
dsl!(DialogCommand:      |self: App, iter|Dsl::take(&self.dialog, iter));
