use crate::*;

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
    /// Iterate over tracks with their corresponding sizes.
    fn tracks_with_sizes (&self, selection: &Selection, editor_width: Option<usize>)
        -> impl TracksSizes<'_>
    {
        let mut x = 0;
        let active_track = if let Some(width) = editor_width {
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

pub trait HasTracksScrolled: HasTracks {
    fn tracks_scroll (&self) -> usize;
}
impl HasTracksScrolled for Arrangement {
    fn tracks_scroll (&self) -> usize { self.tracks_scroll }
}
impl<'a> HasTracksScrolled for ArrangerView<'a> {
    fn tracks_scroll (&self) -> usize { self.arrangement.tracks_scroll() }
}

impl<T: HasTracksScrolled + HasSelection> TracksView for T {}

pub trait TracksView: HasTracks + HasSelection {
    fn view_track_names (&self, theme: ItemTheme) -> impl Content<TuiOut> + use<'_> {
        let mut max_outputs = 0u16;
        for track in self.tracks().iter() {
            max_outputs = max_outputs.max(track.sequencer.midi_outs.len() as u16);
        }
        Bsp::w(
            Fixed::x(20, Tui::bg(theme.darkest.rgb,
                col!(Tui::bold(true, "[t]rack"), "[T] Add"))),
            Align::w(Fixed::y(max_outputs + 1, Tui::bg(theme.darker.rgb,
                Align::w(Fill::x(Map::new(
                    ||self.tracks_with_sizes(&self.project.selection, None).skip(self.track_scroll()),
                    move|(index, track, x1, x2): (usize, &Track, usize, usize), _|
                        Push::x(index as u16 * 14, Fixed::xy(track.width as u16, max_outputs + 1,
                            Tui::bg(track.color.dark.rgb, Align::nw(Bsp::s(Tui::fg(
                                Rgb(255, 255, 255),
                                Tui::bold(true, format!("{}", track.name))
                            ), format!("{index} {x1} {x2}")))))))))))))
    }
    fn view_track_outputs <'a> (&'a self, theme: ItemTheme) -> impl Content<TuiOut> + use<'a> {
        let mut max_outputs = 0u16;
        for track in self.tracks().iter() {
            max_outputs = max_outputs.max(track.sequencer.midi_outs.len() as u16);
        }
        Bsp::w(
            Fixed::x(20, Tui::bg(theme.darkest.rgb,
                col!(Tui::bold(true, "[o]utput"), "[O] Add"))),
            Align::w(Fixed::y(max_outputs + 1, Tui::bg(theme.darker.rgb, Align::w(Fill::x(Map::new(
                ||self.tracks_with_sizes(&self.project.selection, None).skip(self.track_scroll()),
                move|(index, track, x1, x2): (usize, &'a Track, usize, usize), _|
                    Push::x(x2 as u16, Tui::bg(track.color.dark.rgb, Fixed::xy(
                        track.width as u16,
                        max_outputs + 1,
                        Align::nw(Bsp::s(
                            format!("[mut] [sol]"),
                            Map::south(1, ||track.sequencer.midi_outs.iter(),
                                |port, index|Tui::fg(Rgb(255, 255, 255),
                                    format!("{index}: {}", port.name())))))))))))))))
    }
    fn view_track_inputs <'a> (&'a self, theme: ItemTheme) -> impl Content<TuiOut> + use<'a> {
        let mut max_inputs = 0u16;
        for track in self.tracks().iter() {
            max_inputs = max_inputs.max(track.sequencer.midi_ins.len() as u16);
        }
        Bsp::w(
            Fixed::x(20, Tui::bg(theme.darkest.rgb,
                col!(Tui::bold(true, "[i]nputs"), "[I] Add"))),
            Fill::x(Align::w(Fixed::y(max_inputs + 1, Tui::bg(theme.darker.rgb, Align::w(Fill::x(Map::new(
                ||self.tracks_with_sizes(&self.project.selection, None).skip(self.track_scroll()),
                move|(index, track, x1, x2): (usize, &'a Track, usize, usize), _|
                    Push::x(x2 as u16, Fixed::xy(track.width as u16, max_inputs + 1,
                        Tui::bg(track.color.dark.rgb, Align::nw(Bsp::s(
                            format!("[rec] [mon]"),
                            Map::south(1, ||track.sequencer.midi_ins.iter(),
                                |port, index|Tui::fg(Rgb(255, 255, 255),
                                    format!("{index}: {}", port.name()))))))))))))))))
    }
    fn view_track_devices <'a> (&'a self, theme: ItemTheme) -> impl Content<TuiOut> + use<'a> {
        let mut max_devices = 2u16;
        for track in self.tracks().iter() {
            max_devices = max_devices.max(track.devices.len() as u16);
        }
        Bsp::w(
            Fixed::x(20, Tui::bg(theme.darkest.rgb,
                col!(Tui::bold(true, "[d]evice"), "[D] Add"))),
            Fixed::y(max_devices, Tui::bg(theme.darker.rgb, Align::w(Fill::x(Map::new(
                ||self.tracks_with_sizes(&self.project.selection, None).skip(self.track_scroll()),
                move|(index, track, x1, x2): (usize, &'a Track, usize, usize), _|
                    Push::x(x2 as u16, Fixed::xy(track.width as u16, max_devices + 1,
                        Tui::bg(track.color.dark.rgb, Align::nw(Map::south(1, move||0..max_devices,
                            |_, index|format!("{index}: {}", "--------"))))))))))))
    }
}

impl Arrangement {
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
