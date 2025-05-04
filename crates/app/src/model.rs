use crate::*;

#[derive(Default, Debug)]
pub struct Tek {
    /// Must not be dropped for the duration of the process
    pub jack: Jack,
    /// Source of time
    pub clock: Clock,
    /// Theme
    pub color: ItemTheme,
    /// Contains all clips in the project
    pub pool: Option<MidiPool>,
    /// Contains the currently edited MIDI clip
    pub editor: Option<MidiEditor>,
    /// Contains a render of the project arrangement, redrawn on update.
    pub arranger: Arc<RwLock<Buffer>>,
    /// List of global midi inputs
    pub midi_ins: Vec<JackMidiIn>,
    /// List of global midi outputs
    pub midi_outs: Vec<JackMidiOut>,
    /// List of global audio inputs
    pub audio_ins: Vec<JackAudioIn>,
    /// List of global audio outputs
    pub audio_outs: Vec<JackAudioOut>,
    /// Buffer for writing a midi event
    pub note_buf: Vec<u8>,
    /// Buffer for writing a chunk of midi events
    pub midi_buf: Vec<Vec<Vec<u8>>>,
    /// Last track number (to avoid duplicate port names)
    pub track_last: usize,
    /// List of tracks
    pub tracks: Vec<Track>,
    /// Scroll offset of tracks
    pub track_scroll: usize,
    /// List of scenes
    pub scenes: Vec<Scene>,
    /// Scroll offset of scenes
    pub scene_scroll: usize,
    /// Selected UI element
    pub selected: Selection,
    /// Display size
    pub size: Measure<TuiOut>,
    /// Performance counter
    pub perf: PerfModel,
    /// Whether in edit mode
    pub editing: AtomicBool,
    /// Undo history
    pub history: Vec<TekCommand>,
    /// Port handles
    pub ports: std::collections::BTreeMap<u32, Port<Unowned>>,
    // Cache of formatted strings
    pub view_cache: Arc<RwLock<ViewCache>>,
    // Modal overlay
    pub modal: Option<Modal>,
    // View and input definition
    pub config: Configuration
}

impl Tek {

    /// Add multiple tracks
    pub fn tracks_add (
        &mut self,
        count: usize,
        width: Option<usize>,
        mins:  &[PortConnect],
        mouts: &[PortConnect],
    ) -> Usually<()> {
        let jack = self.jack().clone();
        let track_color_1 = ItemColor::random();
        let track_color_2 = ItemColor::random();
        for i in 0..count {
            let color = track_color_1.mix(track_color_2, i as f32 / count as f32).into();
            let mut track = self.track_add(None, Some(color), mins, mouts)?.1;
            if let Some(width) = width {
                track.width = width;
            }
        }
        Ok(())
    }

    /// Add a track
    pub fn track_add (
        &mut self,
        name:  Option<&str>,
        color: Option<ItemTheme>,
        mins:  &[PortConnect],
        mouts: &[PortConnect],
    ) -> Usually<(usize, &mut Track)> {
        self.track_last += 1;
        let name: Arc<str> = name.map_or_else(
            ||format!("Track{:02}", self.track_last).into(),
            |x|x.to_string().into()
        );
        let mut track = Track {
            width:  (name.len() + 2).max(12),
            color:  color.unwrap_or_else(ItemTheme::random),
            player: MidiPlayer::new(
                &format!("{name}"),
                self.jack(),
                Some(self.clock()),
                None,
                mins,
                mouts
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

    /// Add and focus a track
    pub(crate) fn track_add_focus (&mut self) -> Usually<usize> {
        use Selection::*;
        let index = self.track_add(None, None, &[], &[])?.0;
        self.selected = match self.selected {
            Track(_) => Track(index),
            TrackClip { track, scene } => TrackClip { track: index, scene },
            _ => self.selected
        };
        Ok(index)
    }

    /// Delete a track
    pub fn track_del (&mut self, index: usize) -> Usually<()> {
        let exists = self.tracks().get(index).is_some();
        if exists {
            let track = self.tracks_mut().remove(index);
            let Track { player: MidiPlayer { midi_ins, midi_outs, .. }, .. } = track;
            for port in midi_ins.into_iter() {
                port.close()?;
            }
            for port in midi_outs.into_iter() {
                port.close()?;
            }
            for scene in self.scenes_mut().iter_mut() {
                scene.clips.remove(index);
            }
        }
        Ok(())
    }

    /// Add multiple scenes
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

    /// Add a scene
    pub fn scene_add (&mut self, name: Option<&str>, color: Option<ItemTheme>)
        -> Usually<(usize, &mut Scene)>
    {
        let scene = Scene {
            name:  name.map_or_else(||self.scene_default_name(), |x|x.to_string().into()),
            clips: vec![None;self.tracks().len()],
            color: color.unwrap_or_else(ItemTheme::random),
        };
        self.scenes_mut().push(scene);
        let index = self.scenes().len() - 1;
        Ok((index, &mut self.scenes_mut()[index]))
    }

    /// Add and focus an empty scene
    pub fn scene_add_focus (&mut self) -> Usually<usize> {
        use Selection::*;
        let index = self.scene_add(None, None)?.0;
        self.selected = match self.selected {
            Scene(_) => Scene(index),
            TrackClip { track, scene } => TrackClip { track, scene: index },
            _ => self.selected
        };
        Ok(index)
    }

    /// Enqueue clips from a scene across all tracks
    pub fn scene_enqueue (&mut self, scene: usize) {
        for track in 0..self.tracks.len() {
            self.tracks[track].player.enqueue_next(self.scenes[scene].clips[track].as_ref());
        }
    }

    pub fn toggle_editor (&mut self, value: Option<bool>) {
        let editing = self.is_editing();
        let value   = value.unwrap_or_else(||!self.is_editing());
        self.editing.store(value, Relaxed);
        if value {
            self.clip_auto_create();
        } else {
            self.clip_auto_remove();
        }
    }

    pub fn toggle_modal (&mut self, modal: Option<Modal>) {
        self.modal = if self.modal == modal {
            None
        } else {
            modal
        }
    }

    // Create new clip in pool when entering empty cell
    pub fn clip_auto_create (&mut self) {
        if let Some(ref pool) = self.pool
            && let Selection::TrackClip { track, scene } = self.selected
            && let Some(scene) = self.scenes.get_mut(scene)
            && let Some(slot) = scene.clips.get_mut(track)
            && slot.is_none()
        {
            let (index, mut clip) = pool.add_new_clip();
            // autocolor: new clip colors from scene and track color
            clip.write().unwrap().color = ItemColor::random_near(
                self.tracks[track].color.base.mix(
                    scene.color.base,
                    0.5
                ),
                0.2
            ).into();
            if let Some(ref mut editor) = self.editor {
                editor.set_clip(Some(&clip));
            }
            *slot = Some(clip);
        }
    }

    // Remove clip from arrangement when exiting empty clip editor
    pub fn clip_auto_remove (&mut self) {
        if let Some(ref mut pool) = self.pool
            && let Selection::TrackClip { track, scene } = self.selected
            && let Some(scene) = self.scenes.get_mut(scene)
            && let Some(slot) = scene.clips.get_mut(track)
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

    /// Put a clip in a slot
    pub(crate) fn clip_put (
        &mut self, track: usize, scene: usize, clip: Option<Arc<RwLock<MidiClip>>>
    ) -> Option<Arc<RwLock<MidiClip>>> {
        let old = self.scenes[scene].clips[track].clone();
        self.scenes[scene].clips[track] = clip;
        old
    }

    /// Change the color of a clip, returning the previous one
    pub(crate) fn clip_set_color (
        &self, track: usize, scene: usize, color: ItemTheme
    ) -> Option<ItemTheme> {
        self.scenes[scene].clips[track].as_ref().map(|clip|{
            let mut clip = clip.write().unwrap();
            let old = clip.color.clone();
            clip.color = color.clone();
            panic!("{color:?} {old:?}");
            old
        })
    }

    /// Get the clip pool, if present
    pub(crate) fn pool (&self) -> Option<&MidiPool> {
        self.pool.as_ref()
    }

    /// Get the active clip
    pub(crate) fn clip (&self) -> Option<Arc<RwLock<MidiClip>>> {
        self.scene()?.clips.get(self.selected().track()?)?.clone()
    }

    /// Get the active editor
    pub(crate) fn editor (&self) -> Option<&MidiEditor> {
        self.editor.as_ref()
    }

    /// Toggle looping for the active clip
    pub(crate) fn toggle_loop (&mut self) {
        if let Some(clip) = self.clip() {
            clip.write().unwrap().toggle_loop()
        }
    }

    /// Set the selection
    pub(crate) fn select (&mut self, s: Selection) {
        self.selected = s;
        // autoedit: load focused clip in editor.
        if let Some(ref mut editor) = self.editor {
            editor.set_clip(match self.selected {
                Selection::TrackClip { track, scene }
                if let Some(Some(Some(clip))) = self
                    .scenes.get(scene)
                    .map(|s|s.clips.get(track)) => Some(clip),
                _ => None
            });
        }
    }

    /// Stop all playing clips
    pub(crate) fn stop_all (&mut self) {
        for track in 0..self.tracks.len() {
            self.tracks[track].player.enqueue_next(None);
        }
    }

    /// Launch a clip or scene
    pub(crate) fn launch (&mut self) {
        use Selection::*;
        match self.selected {
            Track(t) => {
                self.tracks[t].player.enqueue_next(None)
            },
            TrackClip { track, scene } => {
                self.tracks[track].player.enqueue_next(self.scenes[scene].clips[track].as_ref())
            },
            Scene(s) => {
                for t in 0..self.tracks.len() {
                    self.tracks[t].player.enqueue_next(self.scenes[s].clips[t].as_ref())
                }
            },
            _ => {}
        };
    }

    /// Get the first sampler of the active track
    pub fn sampler (&self) -> Option<&Sampler> {
        self.track().map(|t|t.sampler(0)).flatten()
    }

    /// Get the first sampler of the active track
    pub fn sampler_mut (&mut self) -> Option<&mut Sampler> {
        self.track_mut().map(|t|t.sampler_mut(0)).flatten()
    }

    /// Set the color of the selected entity
    pub fn set_color (&mut self, palette: Option<ItemTheme>) -> Option<ItemTheme> {
        use Selection::*;
        let palette = palette.unwrap_or_else(||ItemTheme::random());
        Some(match self.selected {
            Mix => {
                let old = self.color;
                self.color = palette;
                old
            },
            Scene(s) => {
                let old = self.scenes[s].color;
                self.scenes[s].color = palette;
                old
            }
            Track(t) => {
                let old = self.tracks[t].color;
                self.tracks[t].color = palette;
                old
            }
            TrackClip { track, scene } => {
                if let Some(ref clip) = self.scenes[scene].clips[track] {
                    let mut clip = clip.write().unwrap();
                    let old = clip.color;
                    clip.color = palette;
                    old
                } else {
                    return None
                }
            },
            _ => todo!()
        })
    }

    pub(crate) fn midi_in_add (&mut self) -> Usually<()> {
        self.midi_ins.push(JackMidiIn::new(&self.jack, &format!("M/{}", self.midi_ins.len()), &[])?);
        Ok(())
    }

    pub(crate) fn midi_out_add (&mut self) -> Usually<()> {
        self.midi_outs.push(JackMidiOut::new(&self.jack, &format!("{}/M", self.midi_outs.len()), &[])?);
        Ok(())
    }

    pub(crate) fn device_kinds (&self) -> &'static [&'static str] {
        &[
            "Sampler",
            "Plugin (LV2)",
        ]
    }

    pub(crate) fn device_picker_show (&mut self) {
        self.modal = Some(Modal::Device(0));
    }

    pub(crate) fn device_pick (&mut self, index: usize) {
        self.modal = Some(Modal::Device(index));
    }

    pub(crate) fn device_add (&mut self, index: usize) -> Usually<()> {
        match index {
            0 => self.device_add_sampler(),
            1 => self.device_add_plugin(),
            _ => unreachable!(),
        }
    }

    fn device_add_sampler (&mut self) -> Usually<()> {
        let name = self.jack.with_client(|c|c.name().to_string());
        let midi = self.track().expect("no active track").player.midi_outs[0].name();
        let sampler = if let Ok(sampler) = Sampler::new(
            &self.jack,
            &format!("{}/Sampler", &self.track().expect("no active track").name),
            &[PortConnect::exact(format!("{name}:{midi}"))],
            &[&[], &[]],
            &[&[], &[]]
        ) {
            self.modal = None;
            Device::Sampler(sampler)
        } else {
            self.modal = Some(Modal::Message(Message::FailedToAddDevice));
            return Err("failed to add device".into())
        };
        self.track_mut().expect("no active track").devices.push(sampler);
        Ok(())
    }

    fn device_add_plugin (&mut self) -> Usually<()> {
        todo!();
        Ok(())
    }

    pub(crate) fn message_dismiss (&mut self) {
        self.modal = None;
    }

}

has_size!(<TuiOut>|self: Tek|&self.size);

has_clock!(|self: Tek|self.clock);

has_clips!(|self: Tek|self.pool.as_ref().expect("no clip pool").clips);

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
    is_editing = self.editing.load(Relaxed);
});

pub trait HasSelection {
    fn selected (&self) -> &Selection;
    fn selected_mut (&mut self) -> &mut Selection;
}

/// Various possible modal overlays
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Modal {
    Help,
    Menu,
    Device(usize),
    Message(Message)
}

/// Various possible messages
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Message {
    FailedToAddDevice,
}

content!(TuiOut: |self: Message| match self {
    Self::FailedToAddDevice => "Failed to add device."
});

/// Represents the current user selection in the arranger
#[derive(PartialEq, Clone, Copy, Debug, Default)]
pub enum Selection {
    /// The whole mix is selected
    #[default] Mix,
    /// A MIDI input is selected.
    Input(usize),
    /// A MIDI output is selected.
    Output(usize),
    /// A scene is selected.
    Scene(usize),
    /// A track is selected.
    Track(usize),
    /// A clip (track × scene) is selected.
    TrackClip   { track: usize, scene:  usize },
    /// A track's MIDI input connection is selected.
    TrackInput  { track: usize, port:   usize },
    /// A track's MIDI output connection is selected.
    TrackOutput { track: usize, port:   usize },
    /// A track device slot is selected.
    TrackDevice { track: usize, device: usize },
}

/// Focus identification methods
impl Selection {
    pub fn is_mix (&self) -> bool {
        matches!(self, Self::Mix)
    }
    pub fn is_track (&self) -> bool {
        matches!(self, Self::Track(_))
    }
    pub fn is_scene (&self) -> bool {
        matches!(self, Self::Scene(_))
    }
    pub fn is_clip (&self) -> bool {
        matches!(self, Self::TrackClip {..})
    }
    pub fn track (&self) -> Option<usize> {
        use Selection::*;
        match self {
            Track(track)
            | TrackClip   { track, .. }
            | TrackInput  { track, .. }
            | TrackOutput { track, .. }
            | TrackDevice { track, .. } => Some(*track),
            _ => None
        }
    }
    pub fn track_next (&self, len: usize) -> Self {
        use Selection::*;
        match self {
            Mix => Track(0),
            Scene(s) => TrackClip { track: 0, scene: *s },
            Track(t) => if t + 1 < len {
                Track(t + 1)
            } else {
                Mix
            },
            TrackClip {track, scene} => if track + 1 < len {
                TrackClip { track: track + 1, scene: *scene }
            } else {
                Scene(*scene)
            },
            _ => todo!()
        }
    }
    pub fn track_prev (&self) -> Self {
        use Selection::*;
        match self {
            Mix => Mix,
            Scene(s) => Scene(*s),
            Track(0) => Mix,
            Track(t) => Track(t - 1),
            TrackClip { track: 0, scene } => Scene(*scene),
            TrackClip { track: t, scene } => TrackClip { track: t - 1, scene: *scene },
            _ => todo!()
        }
    }
    pub fn scene (&self) -> Option<usize> {
        use Selection::*;
        match self {
            Scene(scene) | TrackClip { scene, .. } => Some(*scene),
            _ => None
        }
    }
    pub fn scene_next (&self, len: usize) -> Self {
        use Selection::*;
        match self {
            Mix => Scene(0),
            Track(t) => TrackClip { track: *t, scene: 0 },
            Scene(s) => if s + 1 < len {
                Scene(s + 1)
            } else {
                Mix
            },
            TrackClip { track, scene } => if scene + 1 < len {
                TrackClip { track: *track, scene: scene + 1 }
            } else {
                Track(*track)
            },
            _ => todo!()
        }
    }
    pub fn scene_prev (&self) -> Self {
        use Selection::*;
        match self {
            Mix | Scene(0) => Mix,
            Scene(s) => Scene(s - 1),
            Track(t) => Track(*t),
            TrackClip { track, scene: 0 } => Track(*track),
            TrackClip { track, scene } => TrackClip { track: *track, scene: scene - 1 },
            _ => todo!()
        }
    }
    pub fn describe (&self, tracks: &[Track], scenes: &[Scene]) -> Arc<str> {
        use Selection::*;
        format!("{}", match self {
            Mix => "Everything".to_string(),
            Scene(s) => scenes.get(*s)
                .map(|scene|format!("S{s}: {}", &scene.name))
                .unwrap_or_else(||"S??".into()),
            Track(t) => tracks.get(*t)
                .map(|track|format!("T{t}: {}", &track.name))
                .unwrap_or_else(||"T??".into()),
            TrackClip { track, scene } => match (tracks.get(*track), scenes.get(*scene)) {
                (Some(_), Some(s)) => match s.clip(*track) {
                    Some(clip) => format!("T{track} S{scene} C{}", &clip.read().unwrap().name),
                    None       => format!("T{track} S{scene}: Empty")
                },
                _ => format!("T{track} S{scene}: Empty"),
            },
            _ => todo!()
        }).into()
    }
}

impl HasSelection for Tek {
    fn selected (&self) -> &Selection { &self.selected }
    fn selected_mut (&mut self) -> &mut Selection { &mut self.selected }
}

pub trait HasScenes: HasSelection + HasEditor + Send + Sync {
    fn scenes (&self) -> &Vec<Scene>;
    fn scenes_mut (&mut self) -> &mut Vec<Scene>;
    fn scene_longest (&self) -> usize {
        self.scenes().iter().map(|s|s.name.len()).fold(0, usize::max)
    }
    fn scene (&self) -> Option<&Scene> {
        self.selected().scene().and_then(|s|self.scenes().get(s))
    }
    fn scene_mut (&mut self) -> Option<&mut Scene> {
        self.selected().scene().and_then(|s|self.scenes_mut().get_mut(s))
    }
    fn scene_del (&mut self, index: usize) {
        self.selected().scene().and_then(|s|Some(self.scenes_mut().remove(index)));
    }
    /// Set the color of a scene, returning the previous one.
    fn scene_set_color (&mut self, index: usize, color: ItemTheme) -> ItemTheme {
        let scenes = self.scenes_mut();
        let old = scenes[index].color;
        scenes[index].color = color;
        old
    }
    /// Generate the default name for a new scene
    fn scene_default_name (&self) -> Arc<str> {
        format!("Sc{:3>}", self.scenes().len() + 1).into()
    }
}

#[derive(Debug, Default)] pub struct Scene {
    /// Name of scene
    pub name:  Arc<str>,
    /// Clips in scene, one per track
    pub clips: Vec<Option<Arc<RwLock<MidiClip>>>>,
    /// Identifying color of scene
    pub color: ItemTheme,
}

impl Scene {
    /// Returns the pulse length of the longest clip in the scene
    pub fn pulses (&self) -> usize {
        self.clips.iter().fold(0, |a, p|{
            a.max(p.as_ref().map(|q|q.read().unwrap().length).unwrap_or(0))
        })
    }
    /// Returns true if all clips in the scene are
    /// currently playing on the given collection of tracks.
    pub fn is_playing (&self, tracks: &[Track]) -> bool {
        self.clips.iter().any(|clip|clip.is_some()) && self.clips.iter().enumerate()
            .all(|(track_index, clip)|match clip {
                Some(c) => tracks
                    .get(track_index)
                    .map(|track|{
                        if let Some((_, Some(clip))) = track.player().play_clip() {
                            *clip.read().unwrap() == *c.read().unwrap()
                        } else {
                            false
                        }
                    })
                    .unwrap_or(false),
                None => true
            })
    }
    pub fn clip (&self, index: usize) -> Option<&Arc<RwLock<MidiClip>>> {
        match self.clips.get(index) { Some(Some(clip)) => Some(clip), _ => None }
    }
}

impl HasScenes for Tek {
    fn scenes (&self) -> &Vec<Scene> { &self.scenes }
    fn scenes_mut (&mut self) -> &mut Vec<Scene> { &mut self.scenes }
}

pub trait HasTracks: HasSelection + HasClock + HasJack + HasEditor + Send + Sync {
    fn midi_ins (&self) -> &Vec<JackMidiIn>;
    fn midi_outs (&self) -> &Vec<JackMidiOut>;
    fn tracks (&self) -> &Vec<Track>;
    fn tracks_mut (&mut self) -> &mut Vec<Track>;
    fn track_longest (&self) -> usize {
        self.tracks().iter().map(|s|s.name.len()).fold(0, usize::max)
    }
    const WIDTH_OFFSET: usize = 1;
    fn track (&self) -> Option<&Track> {
        self.selected().track().and_then(|s|self.tracks().get(s))
    }
    fn track_mut (&mut self) -> Option<&mut Track> {
        self.selected().track().and_then(|s|self.tracks_mut().get_mut(s))
    }
    /// Set the color of a track
    fn track_set_color (&mut self, index: usize, color: ItemTheme) -> ItemTheme {
        let tracks = self.tracks_mut();
        let old = tracks[index].color;
        tracks[index].color = color;
        old
    }
    /// Toggle track recording
    fn track_toggle_record (&mut self) {
        if let Some(t) = self.selected().track() {
            let tracks = self.tracks_mut();
            tracks[t-1].player.recording = !tracks[t-1].player.recording;
        }
    }
    /// Toggle track monitoring
    fn track_toggle_monitor (&mut self) {
        if let Some(t) = self.selected().track() {
            let tracks = self.tracks_mut();
            tracks[t-1].player.monitoring = !tracks[t-1].player.monitoring;
        }
    }
}

#[derive(Debug, Default)] pub struct Track {
    /// Name of track
    pub name:       Arc<str>,
    /// Preferred width of track column
    pub width:      usize,
    /// Identifying color of track
    pub color:      ItemTheme,
    /// MIDI player state
    pub player:     MidiPlayer,
    /// Device chain
    pub devices:    Vec<Device>,
    /// Inputs of 1st device
    pub audio_ins:  Vec<JackAudioIn>,
    /// Outputs of last device
    pub audio_outs: Vec<JackAudioOut>,
}

has_clock!(|self: Track|self.player.clock);

has_player!(|self: Track|self.player);

impl Track {
    pub const MIN_WIDTH: usize = 9;
    /// Create a new track containing a sequencer.
    pub fn new_sequencer () -> Self {
        let mut track = Self::default();
        track.devices.push(Device::Sequencer(MidiPlayer::default()));
        track
    }
    /// Create a new track containing a sequencer and sampler.
    pub fn new_groovebox (
        jack:       &Jack,
        midi_from:  &[PortConnect],
        audio_from: &[&[PortConnect];2],
        audio_to:   &[&[PortConnect];2],
    ) -> Usually<Self> {
        let mut track = Self::new_sequencer();
        track.devices.push(Device::Sampler(
            Sampler::new(jack, &"sampler", midi_from, audio_from, audio_to)?
        ));
        Ok(track)
    }
    /// Create a new track containing a sampler.
    pub fn new_sampler (
        jack:       &Jack,
        midi_from:  &[PortConnect],
        audio_from: &[&[PortConnect];2],
        audio_to:   &[&[PortConnect];2],
    ) -> Usually<Self> {
        let mut track = Self::default();
        track.devices.push(Device::Sampler(
            Sampler::new(jack, &"sampler", midi_from, audio_from, audio_to)?
        ));
        Ok(track)
    }
    pub fn width_inc (&mut self) {
        self.width += 1;
    }
    pub fn width_dec (&mut self) {
        if self.width > Track::MIN_WIDTH {
            self.width -= 1;
        }
    }
    pub fn sequencer (&self, mut nth: usize) -> Option<&MidiPlayer> {
        for device in self.devices.iter() {
            match device {
                Device::Sequencer(s) => if nth == 0 {
                    return Some(s);
                } else {
                    nth -= 1;
                },
                _ => {}
            }
        }
        None
    }
    pub fn sampler (&self, mut nth: usize) -> Option<&Sampler> {
        for device in self.devices.iter() {
            match device {
                Device::Sampler(s) => if nth == 0 {
                    return Some(s);
                } else {
                    nth -= 1;
                },
                _ => {}
            }
        }
        None
    }
    pub fn sampler_mut (&mut self, mut nth: usize) -> Option<&mut Sampler> {
        for device in self.devices.iter_mut() {
            match device {
                Device::Sampler(s) => if nth == 0 {
                    return Some(s);
                } else {
                    nth -= 1;
                },
                _ => {}
            }
        }
        None
    }
}

impl HasTracks for Tek {
    fn midi_ins (&self) -> &Vec<JackMidiIn> { &self.midi_ins }
    fn midi_outs (&self) -> &Vec<JackMidiOut> { &self.midi_outs }
    fn tracks (&self) -> &Vec<Track> { &self.tracks }
    fn tracks_mut (&mut self) -> &mut Vec<Track> { &mut self.tracks }
}

#[derive(Debug)]
pub struct MidiPool {
    pub visible: bool,
    /// Collection of clips
    pub clips: Arc<RwLock<Vec<Arc<RwLock<MidiClip>>>>>,
    /// Selected clip
    pub clip: AtomicUsize,
    /// Mode switch
    pub mode: Option<PoolMode>,
}

impl Default for MidiPool {
    fn default () -> Self {
        use PoolMode::*;
        Self {
            visible: true,
            clips: Arc::from(RwLock::from(vec![])),
            clip: 0.into(),
            mode: None,
        }
    }
}

has_clips!(|self: MidiPool|self.clips);

has_clip!(|self: MidiPool|self.clips().get(self.clip_index()).map(|c|c.clone()));

from!(|clip:&Arc<RwLock<MidiClip>>|MidiPool = {
    let model = Self::default();
    model.clips.write().unwrap().push(clip.clone());
    model.clip.store(1, Relaxed);
    model
});

impl MidiPool {
    pub fn clip_index (&self) -> usize {
        self.clip.load(Relaxed)
    }
    pub fn set_clip_index (&self, value: usize) {
        self.clip.store(value, Relaxed);
    }
    pub fn mode (&self) -> &Option<PoolMode> {
        &self.mode
    }
    pub fn mode_mut (&mut self) -> &mut Option<PoolMode> {
        &mut self.mode
    }
    pub fn begin_clip_length (&mut self) {
        let length = self.clips()[self.clip_index()].read().unwrap().length;
        *self.mode_mut() = Some(PoolMode::Length(
            self.clip_index(),
            length,
            ClipLengthFocus::Bar
        ));
    }
    pub fn begin_clip_rename (&mut self) {
        let name = self.clips()[self.clip_index()].read().unwrap().name.clone();
        *self.mode_mut() = Some(PoolMode::Rename(
            self.clip_index(),
            name
        ));
    }
    pub fn begin_import (&mut self) -> Usually<()> {
        *self.mode_mut() = Some(PoolMode::Import(
            self.clip_index(),
            FileBrowser::new(None)?
        ));
        Ok(())
    }
    pub fn begin_export (&mut self) -> Usually<()> {
        *self.mode_mut() = Some(PoolMode::Export(
            self.clip_index(),
            FileBrowser::new(None)?
        ));
        Ok(())
    }
    pub fn new_clip (&self) -> MidiClip {
        MidiClip::new("Clip", true, 4 * PPQ, None, Some(ItemTheme::random()))
    }
    pub fn cloned_clip (&self) -> MidiClip {
        let index    = self.clip_index();
        let mut clip = self.clips()[index].read().unwrap().duplicate();
        clip.color   = ItemTheme::random_near(clip.color, 0.25);
        clip
    }
    pub fn add_new_clip (&self) -> (usize, Arc<RwLock<MidiClip>>) {
        let clip = Arc::new(RwLock::new(self.new_clip()));
        let index = {
            let mut clips = self.clips.write().unwrap();
            clips.push(clip.clone());
            clips.len().saturating_sub(1)
        };
        self.clip.store(index, Relaxed);
        (index, clip)
    }
    pub fn delete_clip (&mut self, clip: &MidiClip) -> bool {
        let index = self.clips.read().unwrap().iter().position(|x|*x.read().unwrap()==*clip);
        if let Some(index) = index {
            self.clips.write().unwrap().remove(index);
            return true
        }
        false
    }
}

/// Modes for clip pool
#[derive(Debug, Clone)]
pub enum PoolMode {
    /// Renaming a pattern
    Rename(usize, Arc<str>),
    /// Editing the length of a pattern
    Length(usize, usize, ClipLengthFocus),
    /// Load clip from disk
    Import(usize, FileBrowser),
    /// Save clip to disk
    Export(usize, FileBrowser),
}

/// Focused field of `ClipLength`
#[derive(Copy, Clone, Debug)]
pub enum ClipLengthFocus {
    /// Editing the number of bars
    Bar,
    /// Editing the number of beats
    Beat,
    /// Editing the number of ticks
    Tick,
}

impl ClipLengthFocus {
    pub fn next (&mut self) {
        use ClipLengthFocus::*;
        *self = match self { Bar => Beat, Beat => Tick, Tick => Bar, }
    }
    pub fn prev (&mut self) {
        use ClipLengthFocus::*;
        *self = match self { Bar => Tick, Beat => Bar, Tick => Beat, }
    }
}

/// Displays and edits clip length.
#[derive(Clone)]
pub struct ClipLength {
    /// Pulses per beat (quaver)
    ppq: usize,
    /// Beats per bar
    bpb: usize,
    /// Length of clip in pulses
    pulses: usize,
    /// Selected subdivision
    pub focus: Option<ClipLengthFocus>,
}

impl ClipLength {
    pub fn _new (pulses: usize, focus: Option<ClipLengthFocus>) -> Self {
        Self { ppq: PPQ, bpb: 4, pulses, focus }
    }
    pub fn bars  (&self) -> usize {
        self.pulses / (self.bpb * self.ppq)
    }
    pub fn beats (&self) -> usize {
        (self.pulses % (self.bpb * self.ppq)) / self.ppq
    }
    pub fn ticks (&self) -> usize {
        self.pulses % self.ppq
    }
    pub fn bars_string  (&self) -> Arc<str> {
        format!("{}", self.bars()).into()
    }
    pub fn beats_string (&self) -> Arc<str> {
        format!("{}", self.beats()).into()
    }
    pub fn ticks_string (&self) -> Arc<str> {
        format!("{:>02}", self.ticks()).into()
    }
}

pub type ClipPool = Vec<Arc<RwLock<MidiClip>>>;

pub trait HasClips {
    fn clips <'a> (&'a self) -> std::sync::RwLockReadGuard<'a, ClipPool>;
    fn clips_mut <'a> (&'a self) -> std::sync::RwLockWriteGuard<'a, ClipPool>;
    fn add_clip (&self) -> (usize, Arc<RwLock<MidiClip>>) {
        let clip = Arc::new(RwLock::new(MidiClip::new("Clip", true, 384, None, None)));
        self.clips_mut().push(clip.clone());
        (self.clips().len() - 1, clip)
    }
}

#[macro_export] macro_rules! has_clips {
    (|$self:ident:$Struct:ident$(<$($L:lifetime),*$($T:ident$(:$U:path)?),*>)?|$cb:expr) => {
        impl $(<$($L),*$($T $(: $U)?),*>)? HasClips for $Struct $(<$($L),*$($T),*>)? {
            fn clips <'a> (&'a $self) -> std::sync::RwLockReadGuard<'a, ClipPool>      {
                $cb.read().unwrap()
            }
            fn clips_mut <'a> (&'a $self) -> std::sync::RwLockWriteGuard<'a, ClipPool> {
                $cb.write().unwrap()
            }
        }
    }
}

pub trait HasEditor {
    fn editor (&self) -> &Option<MidiEditor>;
    fn editor_mut (&mut self) -> &Option<MidiEditor>;
    fn is_editing (&self) -> bool { true }
    fn editor_w (&self) -> usize { 0 }
    fn editor_h (&self) -> usize { 0 }
}

#[macro_export] macro_rules! has_editor {
    (|$self:ident: $Struct:ident|{
        editor     = $e0:expr;
        editor_w   = $e1:expr;
        editor_h   = $e2:expr;
        is_editing = $e3:expr;
    }) => {
        impl HasEditor for $Struct {
            fn editor (&$self) -> &Option<MidiEditor> { &$e0 }
            fn editor_mut (&mut $self) -> &Option<MidiEditor> { &mut $e0 }
            fn editor_w (&$self) -> usize { $e1 }
            fn editor_h (&$self) -> usize { $e2 }
            fn is_editing (&$self) -> bool { $e3 }
        }
    };
    (|$self:ident:$Struct:ident$(<$($L:lifetime),*$($T:ident$(:$U:path)?),*>)?|$cb:expr) => {
        impl $(<$($L),*$($T $(: $U)?),*>)? HasEditor for $Struct $(<$($L),*$($T),*>)? {
            fn editor (&$self) -> &MidiEditor { &$cb }
        }
    };
}

/// Contains state for viewing and editing a clip
pub struct MidiEditor {
    /// Size of editor on screen
    pub size: Measure<TuiOut>,
    /// View mode and state of editor
    pub mode: PianoHorizontal,
}

impl std::fmt::Debug for MidiEditor {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("MidiEditor")
            .field("mode", &self.mode)
            .finish()
    }
}

impl Default for MidiEditor {
    fn default () -> Self {
        Self {
            size: Measure::new(),
            mode: PianoHorizontal::new(None),
        }
    }
}


has_size!(<TuiOut>|self: MidiEditor|&self.size);

content!(TuiOut: |self: MidiEditor| {
    self.autoscroll();
    //self.autozoom();
    self.size.of(&self.mode)
});

from!(|clip: &Arc<RwLock<MidiClip>>|MidiEditor = {
    let model = Self::from(Some(clip.clone()));
    model.redraw();
    model
});

from!(|clip: Option<Arc<RwLock<MidiClip>>>|MidiEditor = {
    let mut model = Self::default();
    *model.clip_mut() = clip;
    model.redraw();
    model
});

impl MidiEditor {
    /// Put note at current position
    pub fn put_note (&mut self, advance: bool) {
        let mut redraw = false;
        if let Some(clip) = self.clip() {
            let mut clip   = clip.write().unwrap();
            let note_start = self.time_pos();
            let note_pos   = self.note_pos();
            let note_len   = self.note_len();
            let note_end   = note_start + (note_len.saturating_sub(1));
            let key: u7    = u7::from(note_pos as u8);
            let vel: u7    = 100.into();
            let length     = clip.length;
            let note_end   = note_end % length;
            let note_on = MidiMessage::NoteOn { key, vel };
            if !clip.notes[note_start].iter().any(|msg|*msg == note_on) {
                clip.notes[note_start].push(note_on);
            }
            let note_off = MidiMessage::NoteOff { key, vel };
            if !clip.notes[note_end].iter().any(|msg|*msg == note_off) {
                clip.notes[note_end].push(note_off);
            }
            if advance {
                self.set_time_pos(note_end);
            }
            redraw = true;
        }
        if redraw {
            self.mode.redraw();
        }
    }

    pub fn clip_status (&self) -> impl Content<TuiOut> + '_ {
        let (color, name, length, looped) = if let Some(clip) = self.clip().as_ref().map(|p|p.read().unwrap()) {
            (clip.color, clip.name.clone(), clip.length, clip.looped)
        } else { (ItemTheme::G[64], String::new().into(), 0, false) };
        Bsp::e(
            FieldH(color, "Edit", format!("{name} ({length})")),
            FieldH(color, "Loop", looped.to_string())
        )
    }

    pub fn edit_status (&self) -> impl Content<TuiOut> + '_ {
        let (color, length) = if let Some(clip) = self.clip().as_ref().map(|p|p.read().unwrap()) {
            (clip.color, clip.length)
        } else { (ItemTheme::G[64], 0) };
        let time_pos  = self.time_pos();
        let time_zoom = self.time_zoom().get();
        let time_lock = if self.time_lock().get() { "[lock]" } else { "      " };
        let note_pos  = format!("{:>3}", self.note_pos());
        let note_name = format!("{:4}",  Note::pitch_to_name(self.note_pos()));
        let note_len  = format!("{:>4}", self.note_len());
        Bsp::e(
            FieldH(color, "Time", format!("{length}/{time_zoom}+{time_pos} {time_lock}")),
            FieldH(color, "Note", format!("{note_name} {note_pos} {note_len}")),
        )
    }
}

impl TimeRange for MidiEditor {
    fn time_len   (&self) -> &AtomicUsize { self.mode.time_len()   }
    fn time_zoom  (&self) -> &AtomicUsize { self.mode.time_zoom()  }
    fn time_lock  (&self) -> &AtomicBool  { self.mode.time_lock()  }
    fn time_start (&self) -> &AtomicUsize { self.mode.time_start() }
    fn time_axis  (&self) -> &AtomicUsize { self.mode.time_axis()  }
}

impl NoteRange for MidiEditor {
    fn note_lo   (&self) -> &AtomicUsize { self.mode.note_lo()   }
    fn note_axis (&self) -> &AtomicUsize { self.mode.note_axis() }
}

impl NotePoint for MidiEditor {
    fn note_len     (&self)           -> usize { self.mode.note_len() }
    fn set_note_len (&self, x: usize) -> usize { self.mode.set_note_len(x) }
    fn note_pos     (&self)           -> usize { self.mode.note_pos() }
    fn set_note_pos (&self, x: usize) -> usize { self.mode.set_note_pos(x) }
}

impl TimePoint for MidiEditor {
    fn time_pos     (&self)           -> usize { self.mode.time_pos() }
    fn set_time_pos (&self, x: usize) -> usize { self.mode.set_time_pos(x) }
}

impl MidiViewer for MidiEditor {
    fn buffer_size (&self, clip: &MidiClip) -> (usize, usize) { self.mode.buffer_size(clip) }
    fn redraw      (&self) { self.mode.redraw() }
    fn clip        (&self) -> &Option<Arc<RwLock<MidiClip>>> { self.mode.clip() }
    fn clip_mut    (&mut self) -> &mut Option<Arc<RwLock<MidiClip>>> { self.mode.clip_mut() }
    fn set_clip    (&mut self, p: Option<&Arc<RwLock<MidiClip>>>) { self.mode.set_clip(p) }
}
