use crate::*;

#[derive(Debug, Default)] pub struct Track {
    /// Name of track
    pub name:       Arc<str>,
    /// Preferred width of track column
    pub width:      usize,
    /// Identifying color of track
    pub color:      ItemTheme,
    /// MIDI sequencer state
    pub sequencer:  Sequencer,
    /// Device chain
    pub devices:    Vec<Device>,
    /// Inputs of 1st device
    pub audio_ins:  Vec<JackAudioIn>,
    /// Outputs of last device
    pub audio_outs: Vec<JackAudioOut>,
}

has_clock!(|self: Track|self.sequencer.clock);

has_sequencer!(|self: Track|self.sequencer);

impl Track {
    /// Create a new track with only the default [Sequencer].
    pub fn new (
        name:      &impl AsRef<str>,
        color:     Option<ItemTheme>,
        jack:      &Jack,
        clock:     Option<&Clock>,
        clip:      Option<&Arc<RwLock<MidiClip>>>,
        midi_from: &[PortConnect],
        midi_to:   &[PortConnect],
    ) -> Usually<Self> {
        Ok(Self {
            name: name.as_ref().into(),
            color: color.unwrap_or_default(),
            sequencer: Sequencer::new(
                format!("{}/sequencer", name.as_ref()),
                jack,
                clock,
                clip,
                midi_from,
                midi_to
            )?,
            ..Default::default()
        })
    }
    /// Create a new track connecting the [Sequencer] to a [Sampler].
    pub fn new_with_sampler (
        name:       &impl AsRef<str>,
        color:      Option<ItemTheme>,
        jack:       &Jack,
        clock:      Option<&Clock>,
        clip:       Option<&Arc<RwLock<MidiClip>>>,
        midi_from:  &[PortConnect],
        midi_to:    &[PortConnect],
        audio_from: &[&[PortConnect];2],
        audio_to:   &[&[PortConnect];2],
    ) -> Usually<Self> {
        let mut track = Self::new(
            name, color, jack, clock, clip, midi_from, midi_to
        )?;
        track.devices.push(Device::Sampler(Sampler::new(
            jack,
            &format!("{}/sampler", name.as_ref()),
            &[PortConnect::exact(format!("{}:{}",
                jack.with_client(|c|c.name().to_string()),
                track.sequencer.midi_outs[0].name()
            ))],
            audio_from,
            audio_to
        )?));
        Ok(track)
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

pub trait HasWidth {
    const MIN_WIDTH: usize;
    /// Increment track width.
    fn width_inc (&mut self);
    /// Decrement track width, down to a hardcoded minimum of [Self::MIN_WIDTH].
    fn width_dec (&mut self);
}

impl HasWidth for Track {
    const MIN_WIDTH: usize = 9;
    fn width_inc (&mut self) {
        self.width += 1;
    }
    fn width_dec (&mut self) {
        if self.width > Track::MIN_WIDTH {
            self.width -= 1;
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
            tracks[t-1].sequencer.recording = !tracks[t-1].sequencer.recording;
        }
    }
    /// Toggle track monitoring
    fn track_toggle_monitor (&mut self) {
        if let Some(t) = self.selected().track() {
            let tracks = self.tracks_mut();
            tracks[t-1].sequencer.monitoring = !tracks[t-1].sequencer.monitoring;
        }
    }
}

impl HasTracks for App {
    fn midi_ins (&self) -> &Vec<JackMidiIn> { &self.midi_ins }
    fn midi_outs (&self) -> &Vec<JackMidiOut> { &self.midi_outs }
    fn tracks (&self) -> &Vec<Track> { &self.tracks }
    fn tracks_mut (&mut self) -> &mut Vec<Track> { &mut self.tracks }
}
