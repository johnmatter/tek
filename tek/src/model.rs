use crate::*;
#[derive(Default, Debug)] pub struct Tek {
    /// Must not be dropped for the duration of the process
    pub jack:       Jack,
    /// Source of time
    pub clock:      Clock,
    /// Theme
    pub color:      ItemPalette,
    pub pool:       Option<MidiPool>,
    pub editor:     Option<MidiEditor>,
    pub midi_buf:   Vec<Vec<Vec<u8>>>,
    pub midi_ins:   Vec<JackMidiIn>,
    pub midi_outs:  Vec<JackMidiOut>,
    pub audio_ins:  Vec<JackAudioIn>,
    pub audio_outs: Vec<JackAudioOut>,
    pub note_buf:   Vec<u8>,
    pub tracks:     Vec<Track>,
    pub scenes:     Vec<Scene>,
    pub selected:   Selection,
    pub splits:     Vec<u16>,
    pub size:       Measure<TuiOut>,
    pub perf:       PerfModel,
    pub editing:    AtomicBool,
    pub history:    Vec<TekCommand>,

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
provide!(Selection: |self: Tek| {});
provide!(Arc<RwLock<MidiClip>>: |self: Tek| {});
provide!(Option<Arc<RwLock<MidiClip>>>: |self: Tek| {});
provide_bool!(bool: |self: Tek| {});
provide_num!(isize: |self: Tek| {});
provide_num!(usize: |self: Tek| {
    ":scene"      => self.selected.scene().unwrap_or(0),
    ":scene-last" => self.scenes.len(),
    ":scene-next" => (self.selected.scene().unwrap_or(0) + 1).min(self.scenes.len()),
    ":scene-prev" => self.selected.scene().unwrap_or(0).saturating_sub(1),
    ":track"      => self.selected.track().unwrap_or(0),
    ":track-last" => self.tracks.len(),
    ":track-next" => (self.selected.track().unwrap_or(0) + 1).min(self.tracks.len()),
    ":track-prev" => self.selected.track().unwrap_or(0).saturating_sub(1) });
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

        //let midi_in = JackMidiIn::new(&self.jack, &format!("{}I", &track.name), midi_from)?;
        //midi_in.connect_to_matching()?;
        //track.player.midi_ins.push(midi_in);

        //let midi_out = JackMidiOut::new(&self.jack, &format!("{}O", &track.name), midi_to)?;
        //midi_out.connect_to_matching()?;
        //track.player.midi_outs.push(midi_out);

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
    fn cell <T: Content<TuiOut>> (theme: ItemPalette, field: T) -> impl Content<TuiOut> {
        Tui::fg_bg(theme.lightest.rgb, theme.base.rgb, Fixed::y(1, field))
    }
}
/// Represents the current user selection in the arranger
#[derive(PartialEq, Clone, Copy, Debug, Default)] pub enum Selection {
    /// The whole mix is selected
    #[default] Mix,
    /// A track is selected.
    Track(usize),
    /// A scene is selected.
    Scene(usize),
    /// A clip (track × scene) is selected.
    Clip(usize, usize),
}
/// Focus identification methods
impl Selection {
    fn is_mix   (&self) -> bool { matches!(self, Self::Mix) }
    fn is_track (&self) -> bool { matches!(self, Self::Track(_)) }
    fn is_scene (&self) -> bool { matches!(self, Self::Scene(_)) }
    fn is_clip  (&self) -> bool { matches!(self, Self::Clip(_, _)) }
    pub fn track (&self) -> Option<usize> {
        use Selection::*;
        match self { Clip(t, _) => Some(*t), Track(t) => Some(*t), _ => None }
    }
    pub fn scene (&self) -> Option<usize> {
        use Selection::*;
        match self { Clip(_, s) => Some(*s), Scene(s) => Some(*s), _ => None }
    }
    fn description (&self, tracks: &[Track], scenes: &[Scene]) -> Arc<str> {
        format!("Selected: {}", match self {
            Self::Mix => "Everything".to_string(),
            Self::Track(t) => tracks.get(*t).map(|track|format!("T{t}: {}", &track.name))
                .unwrap_or_else(||"T??".into()),
            Self::Scene(s) => scenes.get(*s).map(|scene|format!("S{s}: {}", &scene.name))
                .unwrap_or_else(||"S??".into()),
            Self::Clip(t, s) => match (tracks.get(*t), scenes.get(*s)) {
                (Some(_), Some(scene)) => match scene.clip(*t) {
                    Some(clip) => format!("T{t} S{s} C{}", &clip.read().unwrap().name),
                    None       => format!("T{t} S{s}: Empty")
                },
                _ => format!("T{t} S{s}: Empty"),
            }
        }).into()
    }
}
impl HasSelection for Tek {
    fn selected (&self) -> &Selection { &self.selected }
    fn selected_mut (&mut self) -> &mut Selection { &mut self.selected }
}
pub trait HasSelection {
    fn selected (&self) -> &Selection;
    fn selected_mut (&mut self) -> &mut Selection;
}
#[derive(Debug, Default)] pub struct Track {
    /// Name of track
    pub name: Arc<str>,
    /// Preferred width of track column
    pub width: usize,
    /// Identifying color of track
    pub color: ItemPalette,
    /// MIDI player state
    pub player: MidiPlayer,
    /// Device chain
    pub devices: Vec<Box<dyn Device>>,
    /// Inputs of 1st device
    pub audio_ins:  Vec<JackAudioIn>,
    /// Outputs of last device
    pub audio_outs: Vec<JackAudioOut>,
}
has_clock!(|self: Track|self.player.clock);
has_player!(|self: Track|self.player);
impl Track {
    const MIN_WIDTH: usize = 9;
    fn width_inc (&mut self) { self.width += 1; }
    fn width_dec (&mut self) { if self.width > Track::MIN_WIDTH { self.width -= 1; } }
}
impl HasTracks for Tek {
    fn midi_ins (&self) -> &Vec<JackMidiIn> { &self.midi_ins }
    fn midi_outs (&self) -> &Vec<JackMidiOut> { &self.midi_outs }
    fn tracks (&self) -> &Vec<Track> { &self.tracks }
    fn tracks_mut (&mut self) -> &mut Vec<Track> { &mut self.tracks }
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
    fn tracks_sizes <'a> (&'a self, editing: bool, bigger: usize)
        -> impl Iterator<Item=(usize, &'a Track, usize, usize)> + Send + Sync + 'a
    {
        let mut x = 0;
        let active = match self.selected() {
            Selection::Track(t)   if editing => Some(t.saturating_sub(1)),
            Selection::Clip(t, _) if editing => Some(t.saturating_sub(1)),
            _ => None
        };
        self.tracks().iter().enumerate().map(move |(index, track)|{
            let width = if Some(index) == active { bigger } else { track.width.max(8) };
            let data = (index, track, x, x + width);
            x += width + Self::WIDTH_OFFSET;
            data
        })
    }
    fn track_next_name (&self) -> Arc<str> {
        format!("Track{:02}", self.tracks().len() + 1).into()
    }
    fn track (&self) -> Option<&Track> {
        self.selected().track().and_then(|s|self.tracks().get(s))
    }
    fn track_mut (&mut self) -> Option<&mut Track> {
        self.selected().track().and_then(|s|self.tracks_mut().get_mut(s))
    }
}
pub trait Device: Send + Sync + std::fmt::Debug {
    fn boxed <'a> (self) -> Box<dyn Device + 'a> where Self: Sized + 'a { Box::new(self) }
}
impl Device for Sampler {}
impl Device for Plugin {}
#[derive(Debug, Default)] pub struct Scene {
    /// Name of scene
    pub name:  Arc<str>,
    /// Clips in scene, one per track
    pub clips: Vec<Option<Arc<RwLock<MidiClip>>>>,
    /// Identifying color of scene
    pub color: ItemPalette,
}
impl Scene {
    /// Returns the pulse length of the longest clip in the scene
    fn pulses (&self) -> usize {
        self.clips.iter().fold(0, |a, p|{
            a.max(p.as_ref().map(|q|q.read().unwrap().length).unwrap_or(0))
        })
    }
    /// Returns true if all clips in the scene are
    /// currently playing on the given collection of tracks.
    fn is_playing (&self, tracks: &[Track]) -> bool {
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
    fn clip (&self, index: usize) -> Option<&Arc<RwLock<MidiClip>>> {
        match self.clips.get(index) { Some(Some(clip)) => Some(clip), _ => None }
    }
}
impl HasScenes for Tek {
    fn scenes (&self) -> &Vec<Scene> { &self.scenes }
    fn scenes_mut (&mut self) -> &mut Vec<Scene> { &mut self.scenes }
}
pub trait HasScenes: HasSelection + HasEditor + Send + Sync {
    fn scenes (&self) -> &Vec<Scene>;
    fn scenes_mut (&mut self) -> &mut Vec<Scene>;
    fn scene_longest (&self) -> usize {
        self.scenes().iter().map(|s|s.name.len()).fold(0, usize::max)
    }
    fn scenes_sizes (&self, editing: bool, height: usize, larger: usize,)
        -> impl Iterator<Item = (usize, &Scene, usize, usize)> + Send + Sync
    {
        let mut y = 0;
        let (selected_track, selected_scene) = match self.selected() {
            Selection::Clip(t, s) => (Some(t.saturating_sub(1)), Some(s.saturating_sub(1))),
            _ => (None, None)
        };
        self.scenes().iter().enumerate().map(move|(s, scene)|{
            let active = editing && selected_track.is_some() && selected_scene == Some(s);
            let height = if active { larger } else { height };
            let data   = (s, scene, y, y + height);
            y += height;
            data
        })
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
}
