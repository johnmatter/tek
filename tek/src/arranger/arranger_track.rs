use crate::*;
#[derive(Clone, Debug)]
pub enum ArrangerTrackCommand {
    Add,
    Delete(usize),
    Stop(usize),
    Swap(usize, usize),
    SetSize(usize),
    SetZoom(usize),
    SetColor(usize, ItemPalette),
}
command!(|self: ArrangerTrackCommand, state: Arranger|match self {
    Self::Add => {
        state.track_add(None, None)?;
        None
    },
    Self::SetColor(index, color) => {
        let old = state.tracks[index].color;
        state.tracks[index].color = color;
        Some(Self::SetColor(index, old))
    },
    Self::Stop(track) => {
        state.tracks[track].player.enqueue_next(None);
        None
    },
    _ => None
});
impl Arranger {
    pub fn track_next_name (&self) -> Arc<str> {
        format!("Trk{:02}", self.tracks.len() + 1).into()
    }
    pub fn track_add (&mut self, name: Option<&str>, color: Option<ItemPalette>)
        -> Usually<&mut ArrangerTrack>
    {
        let name = name.map_or_else(||self.track_next_name(), |x|x.to_string().into());
        let track = ArrangerTrack {
            width:  (name.len() + 2).max(9),
            color:  color.unwrap_or_else(ItemPalette::random),
            player: MidiPlayer::from(&self.clock),
            name,
        };
        self.tracks.push(track);
        let len = self.tracks.len();
        let index = len - 1;
        for scene in self.scenes.iter_mut() {
            while scene.clips.len() < len {
                scene.clips.push(None);
            }
        }
        Ok(&mut self.tracks[index])
    }
    pub fn track_del (&mut self, index: usize) {
        self.tracks.remove(index);
        for scene in self.scenes.iter_mut() {
            scene.clips.remove(index);
        }
    }
    pub fn tracks_add (
        &mut self,
        count: usize,
        width: usize,
        midi_from: &[PortConnection],
        midi_to:   &[PortConnection],
    ) -> Usually<()> {
        let jack = self.jack.clone();
        let track_color_1 = ItemColor::random();
        let track_color_2 = ItemColor::random();
        for i in 0..count {
            let color     = track_color_1.mix(track_color_2, i as f32 / count as f32).into();
            let mut track = self.track_add(None, Some(color))?;
            track.width   = width;
            let port = JackPort::<MidiIn>::new(&jack, &format!("{}I", &track.name), midi_from)?;
            track.player.midi_ins.push(port);
            let port = JackPort::<MidiOut>::new(&jack, &format!("{}O", &track.name), midi_to)?;
            track.player.midi_outs.push(port);
        }
        // TODO: port per track:
        //for connection in midi_from.iter() {
            //let mut split = connection.as_ref().split("=");
            //let number = split.next().unwrap().trim();
            //if let Ok(track) = number.parse::<usize>() {
                //if track < 1 {
                    //panic!("Tracks start from 1")
                //}
                //if track > count {
                    //panic!("Tried to connect track {track} or {count}. Pass -t {track} to increase number of tracks.")
                //}
                //if let Some(port) = split.next() {
                    //if let Some(port) = jack.read().unwrap().client().port_by_name(port).as_ref() {
                        ////jack.read().unwrap().client().connect_ports(port, &self.tracks[track-1].player.midi_ins[0])?;
                    //} else {
                        //panic!("Missing MIDI output: {port}. Use jack_lsp to list all port names.");
                    //}
                //} else {
                    //panic!("No port specified for track {track}. Format is TRACK_NUMBER=PORT_NAME")
                //}
            //} else {
                //panic!("Failed to parse track number: {number}")
            //}
        //}
        //for connection in midi_to.iter() {
            //let mut split = connection.as_ref().split("=");
            //let number = split.next().unwrap().trim();
            //if let Ok(track) = number.parse::<usize>() {
                //if track < 1 {
                    //panic!("Tracks start from 1")
                //}
                //if track > count {
                    //panic!("Tried to connect track {track} or {count}. Pass -t {track} to increase number of tracks.")
                //}
                //if let Some(port) = split.next() {
                    //if let Some(port) = jack.read().unwrap().client().port_by_name(port).as_ref() {
                        ////jack.read().unwrap().client().connect_ports(&self.tracks[track-1].player.midi_outs[0], port)?;
                    //} else {
                        //panic!("Missing MIDI input: {port}. Use jack_lsp to list all port names.");
                    //}
                //} else {
                    //panic!("No port specified for track {track}. Format is TRACK_NUMBER=PORT_NAME")
                //}
            //} else {
                //panic!("Failed to parse track number: {number}")
            //}
        //}
        Ok(())
    }
}
#[derive(Debug)] pub struct ArrangerTrack {
    /// Name of track
    pub name:   Arc<str>,
    /// Preferred width of track column
    pub width:  usize,
    /// Identifying color of track
    pub color:  ItemPalette,
    /// MIDI player state
    pub player: MidiPlayer,
}
has_clock!(|self:ArrangerTrack|self.player.clock());
has_player!(|self:ArrangerTrack|self.player);
impl ArrangerTrack {
    /// Name of track
    pub fn name (&self) -> &Arc<str> {
        &self.name
    }
    /// Preferred width of track column
    fn width (&self) -> usize {
        self.width
    }
    /// Preferred width of track column
    fn width_mut (&mut self) -> &mut usize {
        &mut self.width
    }
    /// Identifying color of track
    pub fn color (&self) -> ItemPalette {
        self.color
    }
    fn longest_name (tracks: &[Self]) -> usize {
        tracks.iter().map(|s|s.name.len()).fold(0, usize::max)
    }
    fn width_inc (&mut self) {
        *self.width_mut() += 1;
    }
    fn width_dec (&mut self) {
        if self.width() > Arranger::TRACK_MIN_WIDTH {
            *self.width_mut() -= 1;
        }
    }
}
/// Hosts the JACK callback for a collection of tracks
pub struct TracksAudio<'a>(
    // Track collection
    pub &'a mut [ArrangerTrack],
    /// Note buffer
    pub &'a mut Vec<u8>,
    /// Note chunk buffer
    pub &'a mut Vec<Vec<Vec<u8>>>,
);
impl Audio for TracksAudio<'_> {
    #[inline] fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        let model         = &mut self.0;
        let note_buffer   = &mut self.1;
        let output_buffer = &mut self.2;
        for track in model.iter_mut() {
            if PlayerAudio(track.player_mut(), note_buffer, output_buffer).process(client, scope) == Control::Quit {
                return Control::Quit
            }
        }
        Control::Continue
    }
}
