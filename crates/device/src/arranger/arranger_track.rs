use crate::*;

#[derive(Debug, Default)]
pub struct Track {
    /// Name of track
    pub name:      Arc<str>,
    /// Identifying color of track
    pub color:     ItemTheme,
    /// Preferred width of track column
    pub width:     usize,
    /// MIDI sequencer state
    pub sequencer: Sequencer,
    /// Device chain
    pub devices:   Vec<Device>,
}

has!(Clock:     |self: Track|self.sequencer.clock);
has!(Sequencer: |self: Track|self.sequencer);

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
        let mut track = Self::new(name, color, jack, clock, clip, midi_from, midi_to)?;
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
    #[cfg(feature = "sampler")]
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
    #[cfg(feature = "sampler")]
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

impl<T: Has<Vec<Track>> + Send + Sync> HasTracks for T {}

pub trait HasTracks: Has<Vec<Track>> + Send + Sync {
    fn tracks (&self) -> &Vec<Track> {
        Has::<Vec<Track>>::get(self)
    }
    fn tracks_mut (&mut self) -> &mut Vec<Track> {
        Has::<Vec<Track>>::get_mut(self)
    }
    /// Run audio callbacks for every track and every device
    fn tracks_render (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        for track in self.tracks_mut().iter_mut() {
            if Control::Quit == PlayerAudio(
                track.sequencer_mut(), &mut self.note_buf, &mut self.midi_buf
            ).process(client, scope) {
                return Control::Quit
            }
            for device in track.devices.iter_mut() {
                if Control::Quit == DeviceAudio(device).process(client, scope) {
                    return Control::Quit
                }
            }
        }
        Control::Continue
    }
    fn track_longest_name (&self) -> usize {
        self.tracks().iter().map(|s|s.name.len()).fold(0, usize::max)
    }
    /// Stop all playing clips
    fn tracks_stop_all (&mut self) {
        for track in self.tracks_mut().iter_mut() {
            track.sequencer.enqueue_next(None);
        }
    }
    /// Stop all playing clips
    fn tracks_launch (&mut self, clips: Option<Vec<Option<Arc<RwLock<MidiClip>>>>>) {
        if let Some(clips) = clips {
            for (clip, track) in clips.iter().zip(self.tracks_mut()) {
                track.sequencer.enqueue_next(clip);
            }
        } else {
            for track in self.tracks_mut().iter_mut() {
                track.sequencer.enqueue_next(None);
            }
        }
    }
    /// Iterate over tracks with their corresponding sizes.
    fn tracks_with_sizes (
        &self,
        selection:    &Option<Selection>,
        editor_width: Option<usize>
    ) -> impl TracksSizes<'_> {
        let mut x = 0;
        let active_track = if let Some(width) = editor_width && let Some(selection) = selection {
            selection.track()
        } else {
            None
        };
        self.tracks().iter().enumerate().map(move |(index, track)|{
            let width = active_track
                .and_then(|_|editor_width)
                .unwrap_or(track.width.max(8));
            let data = (index, track, x, x + width);
            x += width + Self::TRACK_SPACING;
            data
        })
    }
    /// Spacing between tracks.
    const TRACK_SPACING: usize = 0;
}

impl<T: Has<Option<Track>> + Send + Sync> HasTrack for T {}

pub trait HasTrack: Has<Option<Track>> + Send + Sync {
    fn track (&self) -> Option<&Track> {
        Has::<Option<Track>>::get(self).as_ref()
    }
    fn track_mut (&mut self) -> Option<&mut Track> {
        Has::<Option<Track>>::get_mut(self).as_mut()
    }
}

impl<'a> ArrangerView<'a> {
    pub(crate) fn tracks_with_sizes_scrolled (&'a self)
        -> impl TracksSizes<'a>
    {
        self.arrangement
            .tracks_with_sizes(&self.arrangement.selected, self.is_editing.then_some(20/*FIXME*/))
            .map_while(move|(t, track, x1, x2)|{
                (self.width_mid > x2 as u16).then_some((t, track, x1, x2))
            })
    }
}

pub(crate) fn per_track_top <'a, T: Content<TuiOut> + 'a, U: TracksSizes<'a>> (
    width:    u16,
    tracks:   impl Fn() -> U + Send + Sync + 'a,
    callback: impl Fn(usize, &'a Track)->T + Send + Sync + 'a
) -> impl Content<TuiOut> + 'a {
    Align::x(Tui::bg(Reset, Map::new(tracks,
        move|(index, track, x1, x2): (usize, &'a Track, usize, usize), _|{
            let width = (x2 - x1) as u16;
            map_east(x1 as u16, width, Fixed::x(width, Tui::fg_bg(
                track.color.lightest.rgb,
                track.color.base.rgb,
                callback(index, track))))})))
}

pub(crate) fn per_track <'a, T: Content<TuiOut> + 'a, U: TracksSizes<'a>> (
    width:    u16,
    tracks:   impl Fn() -> U + Send + Sync + 'a,
    callback: impl Fn(usize, &'a Track)->T + Send + Sync + 'a
) -> impl Content<TuiOut> + 'a {
    per_track_top(
        width,
        tracks,
        move|index, track|Fill::y(Align::y(callback(index, track)))
    )
}

impl<T: HasTracks + HasScenes + HasClock + HasJack> AddTrack for T {}

pub trait AddTrack: HasTracks + HasScenes + HasClock + HasJack {
    /// Add multiple tracks
    fn tracks_add (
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
    fn track_add (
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
            sequencer: Sequencer::new(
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
}

#[cfg(feature = "sampler")]
impl Arrangement {
    /// Get the first sampler of the active track
    pub fn sampler (&self) -> Option<&Sampler> {
        self.track().map(|t|t.sampler(0)).flatten()
    }
    /// Get the first sampler of the active track
    pub fn sampler_mut (&mut self) -> Option<&mut Sampler> {
        self.track_mut().map(|t|t.sampler_mut(0)).flatten()
    }
}
