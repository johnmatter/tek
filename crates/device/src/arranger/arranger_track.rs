use crate::*;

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
    fn set_mute (track: &mut Track, value: Option<bool>) -> Perhaps<Self> {
        todo!()
    }
    fn set_solo (track: &mut Track, value: Option<bool>) -> Perhaps<Self> {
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
    fn set_size (track: &mut Track, size: usize) -> Perhaps<Self> {
        todo!()
    }
    fn set_zoom (track: &mut Track, zoom: usize) -> Perhaps<Self> {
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

pub trait HasTrack {
    fn track (&self) -> Option<&Track>;
    fn track_mut (&mut self) -> Option<&mut Track>;
    fn view_midi_ins_status (&self, theme: ItemTheme) -> impl Content<TuiOut> {
        self.track().map(|track|{
            let ins = track.sequencer.midi_ins.len() as u16;
            Fixed::xy(20, 1 + ins, Outer(true, Style::default().fg(Tui::g(96))).enclose(
                Fixed::xy(20, 1 + ins, FieldV(theme, format!("MIDI ins:  "),
                    Map::south(1, ||track.sequencer.midi_ins.iter(),
                        |port, index|Fill::x(Align::w(format!(" {index} {}", port.name()))))))))})
    }
    fn view_midi_outs_status (&self, theme: ItemTheme) -> impl Content<TuiOut> {
        self.track().map(|track|{
            let outs = track.sequencer.midi_outs.len() as u16;
            Fixed::xy(20, 1 + outs, Outer(true, Style::default().fg(Tui::g(96))).enclose(
                Fixed::xy(20, 1 + outs, FieldV(theme, format!("MIDI outs:  "),
                    Map::south(1, ||track.sequencer.midi_outs.iter(),
                        |port, index|Fill::x(Align::w(format!(" {index} {}", port.name()))))))))})
    }
    fn view_audio_ins_status (&self, theme: ItemTheme) -> impl Content<TuiOut> {
        self.track().and_then(|track|track.devices.get(0)).map(|device|{
            let ins = device.audio_ins().len() as u16;
            Fixed::xy(20, 1 + ins, Outer(true, Style::default().fg(Tui::g(96))).enclose(
                Fixed::xy(20, 1 + ins, FieldV(theme, format!("Audio ins: "),
                    Map::south(1, ||device.audio_ins().iter(),
                        |port, index|Fill::x(Align::w(format!(" {index} {}", port.name()))))))))})
    }
    fn view_audio_outs_status (&self, theme: ItemTheme) -> impl Content<TuiOut> {
        self.track().and_then(|track|track.devices.last()).map(|device|{
            let outs = device.audio_outs().len() as u16;
            Fixed::xy(20, 1 + outs, Outer(true, Style::default().fg(Tui::g(96))).enclose(
                Fixed::xy(20, 1 + outs, FieldV(theme, format!("Audio outs: "),
                    Map::south(1, ||device.audio_outs().iter(),
                        |port, index|Fill::x(Align::w(format!(" {index} {}", port.name()))))))))})
    }
}

//impl<T: Has<Option<Track>>> HasTrack for T {
    //fn track (&self) -> Option<&Track> {
        //self.get().as_ref()
    //}
    //fn track_mut (&mut self) -> Option<&mut Track> {
        //self.get_mut().as_mut()
    //}
//}
