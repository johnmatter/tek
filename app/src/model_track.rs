use crate::*;
impl Tek {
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
        self.redraw_arranger();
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
    pub fn track_del (&mut self, index: usize) {
        self.tracks_mut().remove(index);
        for scene in self.scenes_mut().iter_mut() {
            scene.clips.remove(index);
        }
    }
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
