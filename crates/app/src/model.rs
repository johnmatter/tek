use crate::*;

#[derive(Default, Debug)]
pub struct App {
    /// Must not be dropped for the duration of the process
    pub jack:  Jack,
    /// Port handles
    pub ports: std::collections::BTreeMap<u32, Port<Unowned>>,
    /// Display size
    pub size: Measure<TuiOut>,
    /// Performance counter
    pub perf: PerfModel,

    // View and input definition
    pub config:  Configuration,
    /// Contains the currently edited musical arrangement
    pub project: Arrangement,
    /// Undo history
    pub history: Vec<AppCommand>,
    // Dialog overlay
    pub dialog:  Option<Dialog>,
    /// Contains the currently edited MIDI clip
    pub editor:  Option<MidiEditor>,

    // Cache of formatted strings
    pub view_cache: Arc<RwLock<ViewCache>>,
    /// Base color.
    pub color: ItemTheme,
}

has!(Option<Selection>: |self: App|self.project.selected);
has!(Vec<JackMidiIn>:   |self: App|self.project.midi_ins);
has!(Vec<JackMidiOut>:  |self: App|self.project.midi_outs);
has!(Vec<Scene>:        |self: App|self.project.scenes);
has!(Vec<Track>:        |self: App|self.project.tracks);
has!(Clock:             |self: App|self.project.clock);

impl App {
    pub fn toggle_dialog (&mut self, dialog: Option<Dialog>) {
        self.dialog = if self.dialog == dialog {
            None
        } else {
            dialog
        }
    }
    pub fn toggle_editor (&mut self, value: Option<bool>) {
        self.editing.store(value.unwrap_or_else(||!self.is_editing()), Relaxed);
        self.arranger.map(|arranger|if value {
            arranger.clip_auto_create();
        } else {
            arranger.clip_auto_remove();
        });
    }
    pub(crate) fn device_pick (&mut self, index: usize) {
        self.dialog = Some(Dialog::Device(index));
    }
    pub(crate) fn device_kinds (&self) -> &'static [&'static str] {
        &[
            "Sampler",
            "Plugin (LV2)",
        ]
    }
    pub(crate) fn device_add (&mut self, index: usize) -> Usually<()> {
        match index {
            0 => self.device_add_sampler(),
            1 => self.device_add_lv2(),
            _ => unreachable!(),
        }
    }
    fn device_add_lv2 (&mut self) -> Usually<()> {
        todo!();
        Ok(())
    }
    fn device_add_sampler (&mut self, jack: &Jack) -> Usually<usize> {
        let name = jack.with_client(|c|c.name().to_string());
        let midi = self.track().expect("no active track").sequencer.midi_outs[0].name();
        let sampler = if let Ok(sampler) = Sampler::new(
            jack,
            &format!("{}/Sampler", Has::<Track>::get(self).name),
            &[PortConnect::exact(format!("{name}:{midi}"))],
            &[&[], &[]],
            &[&[], &[]]
        ) {
            self.dialog = None;
            Device::Sampler(sampler)
        } else {
            self.dialog = Some(Dialog::Message(Message::FailedToAddDevice));
            return Err("failed to add device".into())
        };
        Has::<Track>::get_mut(self).expect("no active track").devices.push(sampler);
        Ok(())
    }
    // Create new clip in pool when entering empty cell
    fn clip_auto_create (&mut self) -> Option<Arc<RwLock<MidiClip>>> {
        if let Some(pool) = Has::<Option<Pool>>::get(self)
            && let Some(Selection::TrackClip { track, scene }) = self.get()
            && let Some(scene) = Has::<Vec<Scene>>::get_mut(self).get_mut(*scene)
            && let Some(slot)  = scene.clips.get_mut(*track)
            && slot.is_none()
            && let Some(track) = Has::<Vec<Track>>::get_mut(self).get_mut(*track)
        {
            let (index, mut clip) = pool.add_new_clip();
            // autocolor: new clip colors from scene and track color
            let color = track.color.base.mix(scene.color.base, 0.5);
            clip.write().unwrap().color = ItemColor::random_near(color, 0.2).into();
            if let Some(ref mut editor) = Has::<Option<MidiEditor>>::get_mut(self) {
                editor.set_clip(Some(&clip));
            }
            *slot = Some(clip.clone());
            Some(clip)
        } else {
            None
        }
    }
}

#[cfg(all(feature = "pool", feature = "editor"))]
pub trait AutoRemove:
    Has<Vec<Scene>> +
    Has<Vec<Track>> +
    Has<Option<MidiEditor>> +
    Has<Option<Selection>> +
    Has<Option<Pool>> +
    Send + Sync
{
    // Remove clip from arrangement when exiting empty clip editor
    fn clip_auto_remove (&mut self) {
        if let Some(ref mut pool) = Has::<Option<Pool>>::get(self)
            && let Some(Selection::TrackClip { track, scene }) = self.get()
            && let Some(scene) = Has::<Vec<Scene>>::get_mut(self).get_mut(*scene)
            && let Some(slot) = scene.clips.get_mut(*track)
            && let Some(clip) = slot.as_mut()
        {
            let mut swapped = None;
            if clip.read().unwrap().count_midi_messages() == 0 {
                std::mem::swap(&mut swapped, slot);
            }
            if let Some(clip) = swapped {
                pool.delete_clip(&clip.read().unwrap());
            }
        }
    }
}


/// Various possible dialog overlays
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Dialog {
    Help,
    Menu,
    Device(usize),
    Message(Message),
    Save(Browser),
    Load(Browser),
    Options,
}

/// Various possible messages
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Message {
    FailedToAddDevice,
}

content!(TuiOut: |self: Message| match self { Self::FailedToAddDevice => "Failed to add device." });
has_size!(<TuiOut>|self: App|&self.size);
has!(Clock: |self: App|self.clock);
has_clips!(|self: App|self.pool.as_ref().expect("no clip pool").clips);
has_editor!(|self: App|{
    editor = self.editor;
    editor_w = {
        let size      = self.size.w();
        let editor    = self.editor.as_ref().expect("missing editor");
        let time_len  = editor.time_len().get();
        let time_zoom = editor.time_zoom().get().max(1);
        (5 + (time_len / time_zoom)).min(size.saturating_sub(20)).max(16)
    };
    editor_h = 15;
    is_editing = self.editing.load(Relaxed);
});

#[tengri_proc::expose]
impl App {
    fn _todo_u16_stub (&self) -> u16 {
        todo!()
    }
    fn _todo_isize_stub (&self) -> isize {
        todo!()
    }
    fn _todo_item_theme_stub (&self) -> ItemTheme {
        todo!()
    }
    fn focus_editor (&self) -> bool {
        self.is_editing()
    }
    fn focus_message (&self) -> bool {
        matches!(self.dialog, Some(Dialog::Message(..)))
    }
    fn focus_device_add (&self) -> bool {
        matches!(self.dialog, Some(Dialog::Device(..)))
    }
    fn focus_browser (&self) -> bool {
        self.browser.is_visible
    }
    fn focus_clip (&self) -> bool {
        !self.is_editing() && self.selected.is_clip()
    }
    fn focus_track (&self) -> bool {
        !self.is_editing() && self.selected.is_track()
    }
    fn focus_scene (&self) -> bool {
        !self.is_editing() && self.selected.is_scene()
    }
    fn focus_mix (&self) -> bool {
        !self.is_editing() && self.selected.is_mix()
    }
    fn focus_pool_import (&self) -> bool {
        matches!(self.pool.as_ref().map(|p|p.mode.as_ref()).flatten(), Some(PoolMode::Import(..)))
    }
    fn focus_pool_export (&self) -> bool {
        matches!(self.pool.as_ref().map(|p|p.mode.as_ref()).flatten(), Some(PoolMode::Export(..)))
    }
    fn focus_pool_rename (&self) -> bool {
        matches!(self.pool.as_ref().map(|p|p.mode.as_ref()).flatten(), Some(PoolMode::Rename(..)))
    }
    fn focus_pool_length (&self) -> bool {
        matches!(self.pool.as_ref().map(|p|p.mode.as_ref()).flatten(), Some(PoolMode::Length(..)))
    }
    fn dialog_device (&self) -> Dialog {
        Dialog::Device(0) // TODO
    }
    fn dialog_device_prev (&self) -> Dialog {
        Dialog::Device(0) // TODO
    }
    fn dialog_device_next (&self) -> Dialog {
        Dialog::Device(0) // TODO
    }
    fn dialog_help (&self) -> Dialog {
        Dialog::Help
    }
    fn dialog_menu (&self) -> Dialog {
        Dialog::Menu
    }
    fn dialog_save (&self) -> Dialog {
        Dialog::Save
    }
    fn dialog_load (&self) -> Dialog {
        Dialog::Load
    }
    fn dialog_options (&self) -> Dialog {
        Dialog::Options
    }
    fn editor_pitch (&self) -> Option<u7> {
        Some((self.editor().map(|e|e.get_note_pos()).unwrap() as u8).into())
    }
    fn scene_count (&self) -> usize {
        self.scenes.len()
    }
    fn scene_selected (&self) -> Option<usize> {
        self.selected.scene()
    }
    fn track_count (&self) -> usize {
        self.tracks.len()
    }
    fn track_selected (&self) -> Option<usize> {
        self.selected.track()
    }
    fn select_scene_next (&self) -> Selection {
        self.selected.scene_next(self.scenes.len())
    }
    fn select_scene_prev (&self) -> Selection {
        self.selected.scene_prev()
    }
    fn select_track_header (&self) -> Selection {
        self.selected.track_header(self.tracks.len())
    }
    fn select_track_next (&self) -> Selection {
        self.selected.track_next(self.tracks.len())
    }
    fn select_track_prev (&self) -> Selection {
        self.selected.track_prev()
    }
    fn clip_selected (&self) -> Option<Arc<RwLock<MidiClip>>> {
        match self.selected {
            Selection::TrackClip { track, scene } => self.scenes[scene].clips[track].clone(),
            _ => None
        }
    }
    fn device_kind (&self) -> usize {
        if let Some(Dialog::Device(index)) = self.dialog {
            index
        } else {
            0
        }
    }
    fn device_kind_prev (&self) -> usize {
        if let Some(Dialog::Device(index)) = self.dialog {
            index.overflowing_sub(1).0.min(self.device_kinds().len().saturating_sub(1))
        } else {
            0
        }
    }
    fn device_kind_next (&self) -> usize {
        if let Some(Dialog::Device(index)) = self.dialog {
            (index + 1) % self.device_kinds().len()
        } else {
            0
        }
    }
}
