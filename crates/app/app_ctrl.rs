use crate::*;
#[derive(Debug)]
pub enum AppCommand {}
handle!(TuiIn:|self: App, input|{
    panic!("wat: {:?}", self.profile);
    for keys in self.profile.mode.keys.iter() {
        panic!("{keys} {:?}", self.config.binds.read().unwrap());
        if let Some(binding) = self.config.binds.read().unwrap().get(keys.as_ref()) {
            panic!("{binding:?}");
        }
    }
    Ok(None)
    //Ok(if let Some(binding) = self.profile.as_ref()
        //.map(|c|c.keys.dispatch(input.event())).flatten()
    //{
        //let binding = binding.clone();
        //let undo = binding.command.clone().execute(self)?;
        //// FIXME failed commands are not persisted in undo history
        ////self.history.push((binding.command.clone(), undo));
        //Some(true)
    //} else {
        //None
    //})
});
dsl_sym!(|app: App| -> isize {
    ":_isize_stub" => -1
});
dsl_sym!(|app: App| -> ItemTheme {
    ":_theme_stub" => Default::default()
});
dsl_sym!(|app: App| -> u16{
    ":w/sidebar"       => app.project.w_sidebar(app.editor().is_some()),
    ":h/sample-detail" => 6.max(app.height() as u16 * 3 / 9),
});
dsl_sym!(|app: App| -> usize {
    ":scene-count"      => app.scenes().len(),
    ":track-count"      => app.tracks().len(),
    ":device-kind"      => app.dialog.device_kind().unwrap_or(0),
    ":device-kind/next" => app.dialog.device_kind_next().unwrap_or(0),
    ":device-kind/prev" => app.dialog.device_kind_prev().unwrap_or(0),
});
dsl_sym!(|app: App| -> bool {
    ":focused/editor"      => app.project.editor.is_some(),
    ":focused/dialog"      => !matches!(app.dialog, Dialog::None),
    ":focused/message"     => matches!(app.dialog, Dialog::Message(..)),
    ":focused/add_device"  => matches!(app.dialog, Dialog::Device(..)),
    ":focused/browser"     => app.dialog.browser().is_some(),
    ":focused/clip"        => !app.focused_editor() && matches!(app.selection(), Selection::TrackClip{..}),
    ":focused/track"       => !app.focused_editor() && matches!(app.selection(), Selection::Track(..)),
    ":focused/scene"       => !app.focused_editor() && matches!(app.selection(), Selection::Scene(..)),
    ":focused/mix"         => !app.focused_editor() && matches!(app.selection(), Selection::Mix),
    ":focused/pool/import" => matches!(app.pool.mode, Some(PoolMode::Import(..))),
    ":focused/pool/export" => matches!(app.pool.mode, Some(PoolMode::Export(..))),
    ":focused/pool/rename" => matches!(app.pool.mode, Some(PoolMode::Rename(..))),
    ":focused/pool/length" => matches!(app.pool.mode, Some(PoolMode::Length(..))),
});
dsl_sym!(|app: App| -> Dialog {
    ":dialog/none"          => Dialog::None,
    ":dialog/options"       => Dialog::Options,
    ":dialog/device"        => Dialog::Device(0),
    ":dialog/device/prev"   => Dialog::Device(0),
    ":dialog/device/next"   => Dialog::Device(0),
    ":dialog/help"          => Dialog::Help(0),
    ":dialog/menu"          => Dialog::Menu(0),
    ":dialog/save"          => Dialog::Browser(BrowserTarget::SaveProject, Browser::new(None).unwrap().into()),
    ":dialog/load"          => Dialog::Browser(BrowserTarget::LoadProject, Browser::new(None).unwrap().into()),
    ":dialog/import/clip"   => Dialog::Browser(BrowserTarget::ImportClip(Default::default()), Browser::new(None).unwrap().into()),
    ":dialog/export/clip"   => Dialog::Browser(BrowserTarget::ExportClip(Default::default()), Browser::new(None).unwrap().into()),
    ":dialog/import/sample" => Dialog::Browser(BrowserTarget::ImportSample(Default::default()), Browser::new(None).unwrap().into()),
    ":dialog/export/sample" => Dialog::Browser(BrowserTarget::ExportSample(Default::default()), Browser::new(None).unwrap().into()),
});
dsl_sym!(|app: App| -> Selection {
    ":select/scene"      => app.selection().select_scene(app.tracks().len()),
    ":select/scene/next" => app.selection().select_scene_next(app.scenes().len()),
    ":select/scene/prev" => app.selection().select_scene_prev(),
    ":select/track"      => app.selection().select_track(app.tracks().len()),
    ":select/track/next" => app.selection().select_track_next(app.tracks().len()),
    ":select/track/prev" => app.selection().select_track_prev(),
});
dsl_sym!(|app: App| -> Option<u7> {
    ":editor/pitch" => Some((app.editor().as_ref().map(|e|e.get_note_pos()).unwrap() as u8).into())
});
dsl_sym!(|app: App| -> Option<usize> {
    ":selected/scene" => app.selection().scene(),
    ":selected/track" => app.selection().track(),
});
dsl_sym!(|app: App| -> Option<Arc<RwLock<MidiClip>>> {
    ":selected/clip" => if let Selection::TrackClip { track, scene } = app.selection() {
        app.scenes()[*scene].clips[*track].clone()
    } else {
        None
    }
});
dsl_exp!(|app: App| -> AppCommand {
    ["stop-all"] => app.project.stop_all(),
    ["enqueue", clip?: Option<Arc<RwLock<MidiClip>>>] => todo!(),
    ["history", delta: isize]                 => todo!(),
    ["zoom",    zoom:  usize]                 => todo!(),
    ["select",  selection: Selection]         => todo!(),
    ["dialog"  / command: DialogCommand]      => todo!(),
    ["project" / command: ArrangementCommand] => todo!(),
    ["clock"   / command: ClockCommand]       => todo!(),
    ["sampler" / command: SamplerCommand]     => todo!(),
    ["pool"    / command: PoolCommand]        => todo!(),
    ["pool"    / editor:  MidiEditCommand]    => todo!(),
});
dsl_exp!(|app: App| -> DialogCommand {});
dsl_exp!(|app: App| -> ArrangementCommand {});
dsl_exp!(|app: App| -> ClockCommand {});
dsl_exp!(|app: App| -> SamplerCommand {});
dsl_exp!(|app: App| -> PoolCommand {});
dsl_exp!(|app: App| -> MidiEditCommand {});
//dsl_bind!(AppCommand: App {
    //enqueue  = |app, clip:  Option<Arc<RwLock<MidiClip>>>| { todo!() };
    //history  = |app, delta: isize| { todo!() };
    //zoom     = |app, zoom:  usize| { todo!() };
    //stop_all = |app| { app.tracks_stop_all(); Ok(None) };
    ////dialog   = |app, command: DialogCommand|
        ////Ok(command.delegate(&mut app.dialog, |c|Self::Dialog{command: c})?);
    //project  = |app, command: ArrangementCommand|
        //Ok(command.delegate(&mut app.project, |c|Self::Project{command: c})?);
    //clock    = |app, command: ClockCommand|
        //Ok(command.execute(app.clock_mut())?.map(|c|Self::Clock{command: c}));
    //sampler  = |app, command: SamplerCommand|
        //Ok(app.project.sampler_mut().map(|s|command.delegate(s, |command|Self::Sampler{command}))
            //.transpose()?.flatten());
    //pool     = |app, command: PoolCommand| {
        //let undo = command.clone().delegate(&mut app.pool, |command|AppCommand::Pool{command})?;
        //// update linked editor after pool action
        //match command {
            //// autoselect: automatically load selected clip in editor
            //PoolCommand::Select { .. } |
            //// autocolor: update color in all places simultaneously
            //PoolCommand::Clip { command: PoolClipCommand::SetColor { .. } } => {
                //let clip = app.pool.clip().clone();
                //app.editor_mut().map(|editor|editor.set_clip(clip.as_ref()))
            //},
            //_ => None
        //};
        //Ok(undo)
    //};
    //select   = |app, selection: Selection| {
        //*app.project.selection_mut() = selection;
        ////todo!
        ////if let Some(ref mut editor) = app.editor_mut() {
            ////editor.set_clip(match selection {
                ////Selection::TrackClip { track, scene } if let Some(Some(Some(clip))) = app
                    ////.project
                    ////.scenes.get(scene)
                    ////.map(|s|s.clips.get(track))
                ////=>
                    ////Some(clip),
                ////_ =>
                    ////None
            ////});
        ////}
        //Ok(None)
        ////("select"  [t: usize, s: usize] Some(match (t.expect("no track"), s.expect("no scene")) {
            ////(0, 0) => Self::Select(Selection::Mix),
            ////(t, 0) => Self::Select(Selection::Track(t)),
            ////(0, s) => Self::Select(Selection::Scene(s)),
            ////(t, s) => Self::Select(Selection::TrackClip { track: t, scene: s }) })))
        //// autoedit: load focused clip in editor.
    //};
    ////fn color (app: &mut App, theme: ItemTheme) -> Perhaps<Self> {
        ////Ok(app.set_color(Some(theme)).map(|theme|Self::Color{theme}))
    ////}
    ////fn launch (app: &mut App) -> Perhaps<Self> {
        ////app.project.launch();
        ////Ok(None)
    ////}
    //toggle_editor = |app, value: bool|{ app.toggle_editor(Some(value)); Ok(None) };
    //editor = |app, command: MidiEditCommand| Ok(if let Some(editor) = app.editor_mut() {
        //let undo = command.clone().delegate(editor, |command|AppCommand::Editor{command})?;
        //// update linked sampler after editor action
        //app.project.sampler_mut().map(|sampler|match command {
            //// autoselect: automatically select sample in sampler
            //MidiEditCommand::SetNotePos { pos } => { sampler.set_note_pos(pos); },
            //_ => {}
        //});
        //undo
    //} else {
        //None
    //});
//});
//take!(ClockCommand       |state: App, iter|Take::take(state.clock(), iter));
//take!(MidiEditCommand    |state: App, iter|Ok(state.editor().map(|x|Take::take(x, iter)).transpose()?.flatten()));
//take!(PoolCommand        |state: App, iter|Take::take(&state.pool, iter));
//take!(SamplerCommand     |state: App, iter|Ok(state.project.sampler().map(|x|Take::take(x, iter)).transpose()?.flatten()));
//take!(ArrangementCommand |state: App, iter|Take::take(&state.project, iter));
//take!(DialogCommand      |state: App, iter|Take::take(&state.dialog, iter));
//has_editor!(|self: App|{
    //editor = self.editor;
    //editor_w = {
        //let size      = self.size.w();
        //let editor    = self.editor.as_ref().expect("missing editor");
        //let time_len  = editor.time_len().get();
        //let time_zoom = editor.time_zoom().get().max(1);
        //(5 + (time_len / time_zoom)).min(size.saturating_sub(20)).max(16)
    //};
    //editor_h = 15;
    //is_editing = self.editor.is_some();
//});
#[tengri_proc::command(Option<Dialog>)] impl DialogCommand {
    fn open (dialog: &mut Option<Dialog>, new: Dialog) -> Perhaps<Self> {
        *dialog = Some(new);
        Ok(None)
    }
    fn close (dialog: &mut Option<Dialog>) -> Perhaps<Self> {
        *dialog = None;
        Ok(None)
    }
}

impl App {
    pub fn toggle_dialog (&mut self, mut dialog: Dialog) -> Dialog {
        std::mem::swap(&mut self.dialog, &mut dialog);
        dialog
    }
    pub fn toggle_editor (&mut self, value: Option<bool>) {
        //FIXME: self.editing.store(value.unwrap_or_else(||!self.is_editing()), Relaxed);
        let value = value.unwrap_or_else(||!self.editor().is_some());
        if value {
            // Create new clip in pool when entering empty cell
            if let Selection::TrackClip { track, scene } = *self.selection()
            && let Some(scene) = self.project.scenes.get_mut(scene)
            && let Some(slot)  = scene.clips.get_mut(track)
            && slot.is_none()
            && let Some(track) = self.project.tracks.get_mut(track)
            {
                let (index, mut clip) = self.pool.add_new_clip();
                // autocolor: new clip colors from scene and track color
                let color = track.color.base.mix(scene.color.base, 0.5);
                clip.write().unwrap().color = ItemColor::random_near(color, 0.2).into();
                if let Some(ref mut editor) = &mut self.project.editor {
                    editor.set_clip(Some(&clip));
                }
                *slot = Some(clip.clone());
                //Some(clip)
            } else {
                //None
            }
        } else if let Selection::TrackClip { track, scene } = *self.selection()
            && let Some(scene) = self.project.scenes.get_mut(scene)
            && let Some(slot) = scene.clips.get_mut(track)
            && let Some(clip) = slot.as_mut()
        {
            // Remove clip from arrangement when exiting empty clip editor
            let mut swapped = None;
            if clip.read().unwrap().count_midi_messages() == 0 {
                std::mem::swap(&mut swapped, slot);
            }
            if let Some(clip) = swapped {
                self.pool.delete_clip(&clip.read().unwrap());
            }
        }
    }
    pub fn browser (&self) -> Option<&Browser> {
        if let Dialog::Browser(_, ref b) = self.dialog { Some(b) } else { None }
    }
    pub fn device_pick (&mut self, index: usize) {
        self.dialog = Dialog::Device(index);
    }
    pub fn add_device (&mut self, index: usize) -> Usually<()> {
        match index {
            0 => {
                let name    = self.jack.with_client(|c|c.name().to_string());
                let midi    = self.project.track().expect("no active track").sequencer.midi_outs[0].port_name();
                let track   = self.track().expect("no active track");
                let port    = format!("{}/Sampler", &track.name);
                let connect = Connect::exact(format!("{name}:{midi}"));
                let sampler = if let Ok(sampler) = Sampler::new(
                    &self.jack, &port, &[connect], &[&[], &[]], &[&[], &[]]
                ) {
                    self.dialog = Dialog::None;
                    Device::Sampler(sampler)
                } else {
                    self.dialog = Dialog::Message("Failed to add device.".into());
                    return Err("failed to add device".into())
                };
                let track   = self.track_mut().expect("no active track");
                track.devices.push(sampler);
                Ok(())
            },
            1 => {
                todo!();
                Ok(())
            },
            _ => unreachable!(),
        }
    }
}

///////////////////////////////////////////////////////////////////////////////////////////////////

//#[derive(Clone, Debug)]
//pub enum DialogCommand {
    //Open { dialog: Dialog },
    //Close
//}

//impl Command<Option<Dialog>> for DialogCommand {
    //fn execute (self, state: &mut Option<Dialog>) -> Perhaps<Self> {
        //match self {
            //Self::Open { dialog } => {
                //*state = Some(dialog);
            //},
            //Self::Close => {
                //*state = None;
            //}
        //};
        //Ok(None)
    //}
//}

//dsl!(DialogCommand: |self: Dialog, iter|todo!());
//Dsl::take(&mut self.dialog, iter));

//#[tengri_proc::command(Option<Dialog>)]//Nope.
//impl DialogCommand {
    //fn open (dialog: &mut Option<Dialog>, new: Dialog) -> Perhaps<Self> {
        //*dialog = Some(new);
        //Ok(None)
    //}
    //fn close (dialog: &mut Option<Dialog>) -> Perhaps<Self> {
        //*dialog = None;
        //Ok(None)
    //}
//}
//
