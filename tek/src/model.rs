use crate::*;
#[derive(Default, Debug)] pub struct Tek {
    /// Must not be dropped for the duration of the process
    pub jack: Jack,
    /// Source of time
    pub clock: Clock,
    /// Theme
    pub color: ItemPalette,
    /// Contains all clips in the project
    pub pool: Option<MidiPool>,
    /// Contains the currently edited MIDI clip
    pub editor: Option<MidiEditor>,
    /// Contains a render of the project arrangement, redrawn on update.
    pub arranger: Arc<RwLock<Buffer>>,
    pub midi_ins: Vec<JackMidiIn>,
    pub midi_outs: Vec<JackMidiOut>,
    pub audio_ins: Vec<JackAudioIn>,
    pub audio_outs: Vec<JackAudioOut>,
    pub note_buf: Vec<u8>,
    pub midi_buf: Vec<Vec<Vec<u8>>>,

    pub tracks: Vec<Track>,
    pub track_scroll: usize,

    pub scenes: Vec<Scene>,
    pub scene_scroll: usize,

    pub selected: Selection,
    pub size: Measure<TuiOut>,
    pub perf: PerfModel,
    pub editing: AtomicBool,
    pub history: Vec<TekCommand>,
    pub ports: std::collections::BTreeMap<u32, Port<Unowned>>,

    /// View definition
    pub view:       SourceIter<'static>,
    // Input definitions
    pub keys:       SourceIter<'static>,
    pub keys_clip:  SourceIter<'static>,
    pub keys_track: SourceIter<'static>,
    pub keys_scene: SourceIter<'static>,
    pub keys_mix:   SourceIter<'static>,

    pub(crate) fmtd: Arc<RwLock<ViewCache>>,
}
has_size!(<TuiOut>|self: Tek|&self.size);
has_clock!(|self: Tek|self.clock);
has_clips!(|self: Tek|self.pool.as_ref().expect("no clip pool").clips);
//has_sampler!(|self: Tek|{
    //sampler = self.sampler;
    //index   = self.editor.as_ref().map(|e|e.note_pos()).unwrap_or(0); });
has_editor!(|self: Tek|{
    editor = self.editor;
    editor_w = {
        let size      = self.size.w();
        let editor    = self.editor.as_ref().expect("missing editor");
        let time_len  = editor.time_len().get();
        let time_zoom = editor.time_zoom().get().max(1);
        (5 + (time_len / time_zoom)).min(size.saturating_sub(20)).max(16)
    };
    editor_h = 15;
    is_editing = self.editing.load(Relaxed); });
provide!(Color: |self: Tek| {});
provide!(Arc<RwLock<MidiClip>>: |self: Tek| {});
provide!(Option<Arc<RwLock<MidiClip>>>: |self: Tek| {
    ":clip" => match self.selected {
        Selection::Clip(t, s) => self.scenes[s].clips[t].clone(),
        _ => None
    }
});
provide_bool!(bool: |self: Tek| {});
provide_num!(isize: |self: Tek| {});
provide_num!(usize: |self: Tek| {
    ":scene-last" => self.scenes.len(),
    ":track-last" => self.tracks.len() });
provide!(Option<usize>: |self: Tek| {
    ":scene" => self.selected.scene(),
    ":track" => self.selected.track() });
provide!(Selection: |self: Tek| {
    ":scene-next" => match self.selected {
        Selection::Mix => Selection::Scene(0),
        Selection::Track(t) => Selection::Clip(t, 0),
        Selection::Scene(s) if s + 1 < self.scenes.len() => Selection::Scene(s + 1),
        Selection::Scene(s) => Selection::Mix,
        Selection::Clip(t, s) if s + 1 < self.scenes.len() => Selection::Clip(t, s + 1),
        Selection::Clip(t, s) => Selection::Track(t),
    },
    ":scene-prev" => match self.selected {
        Selection::Mix => Selection::Mix,
        Selection::Track(t) => Selection::Track(t),
        Selection::Scene(0) => Selection::Mix,
        Selection::Scene(s) => Selection::Scene(s - 1),
        Selection::Clip(t, 0) => Selection::Track(t),
        Selection::Clip(t, s) => Selection::Clip(t, s - 1),
    },
    ":track-next" => match self.selected {
        Selection::Mix => Selection::Track(0),
        Selection::Track(t) if t + 1 < self.tracks.len() => Selection::Track(t + 1),
        Selection::Track(t) => Selection::Mix,
        Selection::Scene(s) => Selection::Clip(0, s),
        Selection::Clip(t, s) if t + 1 < self.tracks.len() => Selection::Clip(t + 1, s),
        Selection::Clip(t, s) => Selection::Scene(s),
    },
    ":track-prev" => match self.selected {
        Selection::Mix => Selection::Mix,
        Selection::Scene(s) => Selection::Scene(s),
        Selection::Track(0) => Selection::Mix,
        Selection::Track(t) => Selection::Track(t - 1),
        Selection::Clip(0, s) => Selection::Scene(s),
        Selection::Clip(t, s) => Selection::Clip(t - 1, s),
    },
});
impl Tek {
    pub fn scenes_add (&mut self, n: usize) -> Usually<()> {
        let scene_color_1 = ItemColor::random();
        let scene_color_2 = ItemColor::random();
        for i in 0..n {
            let _ = self.scene_add(None, Some(
                scene_color_1.mix(scene_color_2, i as f32 / n as f32).into()
            ))?;
        }
        Ok(())
    }
    pub fn scene_add (&mut self, name: Option<&str>, color: Option<ItemPalette>)
        -> Usually<(usize, &mut Scene)>
    {
        let scene = Scene {
            name:  name.map_or_else(||self.scene_default_name(), |x|x.to_string().into()),
            clips: vec![None;self.tracks().len()],
            color: color.unwrap_or_else(ItemPalette::random),
        };
        self.scenes_mut().push(scene);
        let index = self.scenes().len() - 1;
        Ok((index, &mut self.scenes_mut()[index]))
    }
    pub fn scene_default_name (&self) -> Arc<str> {
        format!("Sc{:3>}", self.scenes().len() + 1).into()
    }
    pub fn tracks_add (
        &mut self, count: usize, width: Option<usize>,
        midi_from: &[PortConnect], midi_to: &[PortConnect],
    ) -> Usually<()> {
        let jack = self.jack().clone();
        let track_color_1 = ItemColor::random();
        let track_color_2 = ItemColor::random();
        for i in 0..count {
            let color = track_color_1.mix(track_color_2, i as f32 / count as f32).into();
            let mut track = self.track_add(None, Some(color), midi_from, midi_to)?.1;
            if let Some(width) = width {
                track.width = width;
            }
        }
        Ok(())
    }
    pub fn track_add (
        &mut self, name: Option<&str>, color: Option<ItemPalette>,
        midi_froms: &[PortConnect],
        midi_tos:   &[PortConnect],
    ) -> Usually<(usize, &mut Track)> {
        let name = name.map_or_else(||self.track_next_name(), |x|x.to_string().into());
        let mut track = Track {
            width:  (name.len() + 2).max(12),
            color:  color.unwrap_or_else(ItemPalette::random),
            player: MidiPlayer::new(
                &format!("{name}"),
                self.jack(),
                Some(self.clock()),
                None,
                midi_froms,
                midi_tos
            )?,
            name,
            ..Default::default()
        };
        self.tracks_mut().push(track);
        let len = self.tracks().len();
        let index = len - 1;
        for scene in self.scenes_mut().iter_mut() {
            while scene.clips.len() < len {
                scene.clips.push(None);
            }
        }
        Ok((index, &mut self.tracks_mut()[index]))
    }
    fn clip (&self) -> Option<Arc<RwLock<MidiClip>>> {
        self.scene()?.clips.get(self.selected().track()?)?.clone()
    }
    fn toggle_loop (&mut self) {
        if let Some(clip) = self.clip() {
            clip.write().unwrap().toggle_loop()
        }
    }
    pub fn track_del (&mut self, index: usize) {
        self.tracks_mut().remove(index);
        for scene in self.scenes_mut().iter_mut() {
            scene.clips.remove(index);
        }
    }
    fn activate (&mut self) -> Usually<()> {
        let selected = self.selected().clone();
        match selected {
            Selection::Scene(s) => {
                let mut clips = vec![];
                for (t, _) in self.tracks().iter().enumerate() {
                    clips.push(self.scenes()[s].clips[t].clone());
                }
                for (t, track) in self.tracks_mut().iter_mut().enumerate() {
                    if track.player.play_clip.is_some() || clips[t].is_some() {
                        track.player.enqueue_next(clips[t].as_ref());
                    }
                }
                if self.clock().is_stopped() {
                    self.clock().play_from(Some(0))?;
                }
            },
            Selection::Clip(t, s) => {
                let clip = self.scenes()[s].clips[t].clone();
                self.tracks_mut()[t].player.enqueue_next(clip.as_ref());
            },
            _ => {}
        }
        Ok(())
    }
}
pub trait Device: Send + Sync + std::fmt::Debug {
    fn boxed <'a> (self) -> Box<dyn Device + 'a> where Self: Sized + 'a { Box::new(self) }
}
impl Device for Sampler {}
impl Device for Plugin {}
