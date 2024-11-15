use crate::*;

pub trait HasTracks<T: ArrangerTrackApi> {
    fn tracks (&self) -> &Vec<T>;
    fn tracks_mut (&mut self) -> &mut Vec<T>;

    fn track_default_name (&self) -> String {
        format!("Track {}", self.tracks().len() + 1)
    }
    fn track_add (&mut self, name: Option<&str>, color: Option<ItemColor>)
        -> Usually<&mut T>
    {
        let name = name.map_or_else(||self.track_default_name(), |x|x.to_string());
        let track = ArrangerTrack {
            width:  name.len() + 2,
            color:  color.unwrap_or_else(||ItemColor::random()),
            player: MIDIPlayer::new(&self.jack(), &self.clock(), name.as_str())?,
            name:   Arc::new(name.into()),
        };
        self.tracks_mut().push(track);
        let index = self.tracks().len() - 1;
        Ok(&mut self.tracks_mut()[index])
    }
    fn track_del (&mut self, index: usize) {
        self.tracks_mut().remove(index);
        for scene in self.scenes_mut().iter_mut() {
            scene.clips.remove(index);
        }
    }
}

#[derive(Clone, Debug)]
pub enum ArrangerTrackCommand {
    Add,
    Delete(usize),
    RandomColor,
    Stop,
    Swap(usize, usize),
    SetSize(usize),
    SetZoom(usize),
}

//impl<T: ArrangerApi> Command<T> for ArrangerTrackCommand {
    //fn execute (self, state: &mut T) -> Perhaps<Self> {
        //match self {
            //Self::Delete(index) => { state.track_del(index); },
            //_ => todo!()
        //}
        //Ok(None)
    //}
//}

pub trait ArrangerTrackApi: Sized {
    /// Name of track
    fn name (&self) -> Arc<RwLock<String>>;
    /// Preferred width of track column
    fn width (&self) -> usize;
    /// Preferred width of track column
    fn width_mut (&mut self) -> &mut usize;
    /// Identifying color of track
    fn color (&self) -> ItemColor;
    /// The MIDI player for the track
    fn player (&self) -> MIDIPlayer;

    fn longest_name (tracks: &[Self]) -> usize {
        tracks.iter().map(|s|s.name().read().unwrap().len()).fold(0, usize::max)
    }

    const MIN_WIDTH: usize = 3;

    fn width_inc (&mut self) {
        *self.width_mut() += 1;
    }

    fn width_dec (&mut self) {
        if self.width() > Self::MIN_WIDTH {
            *self.width_mut() -= 1;
        }
    }
}
