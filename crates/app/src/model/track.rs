use crate::*;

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

impl HasTracks for Tek {
    fn midi_ins (&self) -> &Vec<JackMidiIn> { &self.midi_ins }
    fn midi_outs (&self) -> &Vec<JackMidiOut> { &self.midi_outs }
    fn tracks (&self) -> &Vec<Track> { &self.tracks }
    fn tracks_mut (&mut self) -> &mut Vec<Track> { &mut self.tracks }
}
