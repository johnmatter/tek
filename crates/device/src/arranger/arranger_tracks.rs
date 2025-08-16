use crate::*;

impl Arrangement {
    /// Add multiple tracks
    pub fn tracks_add (
        &mut self,
        count: usize, width: Option<usize>,
        mins: &[Connect], mouts: &[Connect],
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
        name:  Option<&str>, color: Option<ItemTheme>,
        mins:  &[Connect], mouts: &[Connect],
    ) -> Usually<(usize, &mut Track)> {
        let name: Arc<str> = name.map_or_else(
            ||format!("trk{:02}", self.track_last).into(),
            |x|x.to_string().into()
        );
        self.track_last += 1;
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

impl<T: Has<Vec<Track>> + Send + Sync> HasTracks for T {}

pub trait HasTracks: Has<Vec<Track>> + Send + Sync {
    fn tracks (&self) -> &Vec<Track> {
        Has::<Vec<Track>>::get(self)
    }
    fn tracks_mut (&mut self) -> &mut Vec<Track> {
        Has::<Vec<Track>>::get_mut(self)
    }
    /// Run audio callbacks for every track and every device
    fn process_tracks (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        for track in self.tracks_mut().iter_mut() {
            if Control::Quit == Audio::process(&mut track.sequencer, client, scope) {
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
                track.sequencer.enqueue_next(clip.as_ref());
            }
        } else {
            for track in self.tracks_mut().iter_mut() {
                track.sequencer.enqueue_next(None);
            }
        }
    }
    /// Spacing between tracks.
    const TRACK_SPACING: usize = 0;
}

pub trait HasTrackScroll: HasTracks {
    fn track_scroll (&self) -> usize;
}
impl HasTrackScroll for Arrangement {
    fn track_scroll (&self) -> usize { self.track_scroll }
}

impl<T: MaybeHas<Track>> HasTrack for T {
    fn track (&self) -> Option<&Track> {
        self.get()
    }
    fn track_mut (&mut self) -> Option<&mut Track> {
        self.get_mut()
    }
}

#[tengri_proc::expose]
impl Track {
    fn _todo_opt_bool_stub_ (&self) -> Option<bool> { todo!() }
    fn _todo_usize_stub_ (&self) -> usize { todo!() }
    fn _todo_arc_str_stub_ (&self) -> Arc<str> { todo!() }
    fn _todo_item_theme_stub (&self) -> ItemTheme { todo!() }
}

#[tengri_proc::command(Track)]
impl TrackCommand {
    fn set_name (track: &mut Track, mut name: Arc<str>) -> Perhaps<Self> {
        std::mem::swap(&mut name, &mut track.name);
        Ok(Some(Self::SetName { name }))
    }
    fn set_color (track: &mut Track, mut color: ItemTheme) -> Perhaps<Self> {
        std::mem::swap(&mut color, &mut track.color);
        Ok(Some(Self::SetColor { color }))
    }
    fn set_mute (_track: &mut Track, _value: Option<bool>) -> Perhaps<Self> {
        todo!()
    }
    fn set_solo (_track: &mut Track, _value: Option<bool>) -> Perhaps<Self> {
        todo!()
    }
    fn set_rec (track: &mut Track, value: Option<bool>) -> Perhaps<Self> {
        let current = track.sequencer.recording;
        let value = value.unwrap_or(!current);
        Ok((value != current).then_some(Self::SetRec { value: Some(current) }))
    }
    fn set_mon (track: &mut Track, value: Option<bool>) -> Perhaps<Self> {
        let current = track.sequencer.monitoring;
        let value = value.unwrap_or(!current);
        Ok((value != current).then_some(Self::SetRec { value: Some(current) }))
    }
    fn set_size (_track: &mut Track, _size: usize) -> Perhaps<Self> {
        todo!()
    }
    fn set_zoom (_track: &mut Track, _zoom: usize) -> Perhaps<Self> {
        todo!()
    }
    fn stop (track: &mut Track) -> Perhaps<Self> {
        track.sequencer.enqueue_next(None);
        Ok(None)
    }
}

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
        jack:      &Jack<'static>,
        clock:     Option<&Clock>,
        clip:      Option<&Arc<RwLock<MidiClip>>>,
        midi_from: &[Connect],
        midi_to:   &[Connect],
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
        jack:       &Jack<'static>,
        clock:      Option<&Clock>,
        clip:       Option<&Arc<RwLock<MidiClip>>>,
        midi_from:  &[Connect],
        midi_to:    &[Connect],
        audio_from: &[&[Connect];2],
        audio_to:   &[&[Connect];2],
    ) -> Usually<Self> {
        let mut track = Self::new(name, color, jack, clock, clip, midi_from, midi_to)?;
        let client_name = jack.with_client(|c|c.name().to_string());
        let port_name   = track.sequencer.midi_outs[0].port_name();
        let connect     = [Connect::exact(format!("{client_name}:{}", port_name))];
        track.devices.push(Device::Sampler(Sampler::new(
            jack, &format!("{}/sampler", name.as_ref()), &connect, audio_from, audio_to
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

pub trait HasTrack {
    fn track (&self) -> Option<&Track>;
    fn track_mut (&mut self) -> Option<&mut Track>;
    fn view_midi_ins_status (&self, theme: ItemTheme) -> impl Content<TuiOut> {
        self.track().map(|track|{
            let ins = track.sequencer.midi_ins.len() as u16;
            Fixed::xy(20, 1 + ins, Outer(true, Style::default().fg(Tui::g(96))).enclose(
                Fixed::xy(20, 1 + ins, FieldV(theme, format!("MIDI ins:  "),
                    Map::south(1, ||track.sequencer.midi_ins.iter(),
                        |port, index|Fill::x(Align::w(format!(" {index} {}", port.port_name()))))))))})
    }
    fn view_midi_outs_status (&self, theme: ItemTheme) -> impl Content<TuiOut> {
        self.track().map(|track|{
            let outs = track.sequencer.midi_outs.len() as u16;
            Fixed::xy(20, 1 + outs, Outer(true, Style::default().fg(Tui::g(96))).enclose(
                Fixed::xy(20, 1 + outs, FieldV(theme, format!("MIDI outs:  "),
                    Map::south(1, ||track.sequencer.midi_outs.iter(),
                        |port, index|Fill::x(Align::w(format!(" {index} {}", port.port_name()))))))))})
    }
    fn view_audio_ins_status (&self, theme: ItemTheme) -> impl Content<TuiOut> {
        self.track().and_then(|track|track.devices.get(0)).map(|device|{
            let ins = device.audio_ins().len() as u16;
            Fixed::xy(20, 1 + ins, Outer(true, Style::default().fg(Tui::g(96))).enclose(
                Fixed::xy(20, 1 + ins, FieldV(theme, format!("Audio ins: "),
                    Map::south(1, ||device.audio_ins().iter(),
                        |port, index|Fill::x(Align::w(format!(" {index} {}", port.port_name()))))))))})
    }
    fn view_audio_outs_status (&self, theme: ItemTheme) -> impl Content<TuiOut> {
        self.track().and_then(|track|track.devices.last()).map(|device|{
            let outs = device.audio_outs().len() as u16;
            Fixed::xy(20, 1 + outs, Outer(true, Style::default().fg(Tui::g(96))).enclose(
                Fixed::xy(20, 1 + outs, FieldV(theme, format!("Audio outs: "),
                    Map::south(1, ||device.audio_outs().iter(),
                        |port, index|Fill::x(Align::w(format!(" {index} {}", port.port_name()))))))))})
    }
}

impl Track {
    pub fn per <'a, T: Content<TuiOut> + 'a, U: TracksSizes<'a>> (
        tracks:   impl Fn() -> U + Send + Sync + 'a,
        callback: impl Fn(usize, &'a Track)->T + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        Map::new(tracks,
            move|(index, track, x1, x2): (usize, &'a Track, usize, usize), _|{
                let width = (x2 - x1) as u16;
                map_east(x1 as u16, width, Fixed::x(width, Tui::fg_bg(
                    track.color.lightest.rgb,
                    track.color.base.rgb,
                    callback(index, track))))})
    }
}

pub(crate) fn per_track_top <'a, T: Content<TuiOut> + 'a, U: TracksSizes<'a>> (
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
    tracks:   impl Fn() -> U + Send + Sync + 'a,
    callback: impl Fn(usize, &'a Track)->T + Send + Sync + 'a
) -> impl Content<TuiOut> + 'a {
    per_track_top(tracks, move|index, track|Fill::y(Align::y(callback(index, track))))
}

pub(crate) fn io_ports <'a, T: PortsSizes<'a>> (
    fg: Color, bg: Color, iter: impl Fn()->T + Send + Sync + 'a
) -> impl Content<TuiOut> + 'a {
    Map::new(iter, move|(
        _index, name, connections, y, y2
    ): (usize, &'a Arc<str>, &'a [Connect], usize, usize), _|
        map_south(y as u16, (y2-y) as u16, Bsp::s(
            Fill::x(Tui::bold(true, Tui::fg_bg(fg, bg, Align::w(Bsp::e(" 󰣲 ", name))))),
            Map::new(||connections.iter(), move|connect: &'a Connect, index|map_south(index as u16, 1,
                Fill::x(Align::w(Tui::bold(false, Tui::fg_bg(fg, bg,
                    &connect.info)))))))))
}

pub(crate) fn io_conns <'a, T: PortsSizes<'a>> (
    fg: Color, bg: Color, iter: impl Fn()->T + Send + Sync + 'a
) -> impl Content<TuiOut> + 'a {
    Map::new(iter, move|(
        _index, _name, connections, y, y2
    ): (usize, &'a Arc<str>, &'a [Connect], usize, usize), _|
        map_south(y as u16, (y2-y) as u16, Bsp::s(
            Fill::x(Tui::bold(true, wrap(bg, fg, Fill::x(Align::w("▞▞▞▞ ▞▞▞▞"))))),
            Map::new(||connections.iter(), move|_conn, index|map_south(index as u16, 1,
                Fill::x(Align::w(Tui::bold(false, wrap(bg, fg, Fill::x(""))))))))))
}
            //track_scroll:   Fill::x(Fixed::y(1, ScrollbarH {
                //offset: arrangement.track_scroll,
                //length: h_tracks_area as usize,
                //total:  h_scenes      as usize,
            //})),
