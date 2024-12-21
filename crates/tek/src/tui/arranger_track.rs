use crate::*;
use KeyCode::{Char, Delete};

#[derive(Debug)] pub struct ArrangerTrack {
    /// Name of track
    pub(crate) name:    Arc<RwLock<String>>,
    /// Preferred width of track column
    pub(crate) width:   usize,
    /// Identifying color of track
    pub(crate) color:   ItemPalette,
    /// MIDI player state
    pub(crate) player:  PhrasePlayerModel,
}
has_clock!(|self:ArrangerTrack|self.player.clock());
has_player!(|self:ArrangerTrack|self.player);
impl ArrangerTrack {
    pub fn widths (tracks: &[Self]) -> Vec<(usize, usize)> {
        let mut widths = vec![];
        let mut total = 0;
        for track in tracks.iter() {
            let width = track.width;
            widths.push((width, total));
            total += width;
        }
        widths.push((0, total));
        widths
    }
    pub fn with_widths (tracks: &[ArrangerTrack])
        -> impl Iterator<Item = (usize, &ArrangerTrack, usize, usize)>
    {
        let mut x = 0;
        tracks.iter().enumerate().map(move |(index, track)|{
            let data = (index, track, x, x + track.width);
            x += track.width;
            data
        })
    }
}
impl ArrangerTrackApi for ArrangerTrack {
    /// Name of track
    fn name (&self) -> &Arc<RwLock<String>> {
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
    fn color (&self) -> ItemPalette {
        self.color
    }
}

pub trait HasTracks<T: ArrangerTrackApi>: Send + Sync {
    fn tracks (&self) -> &Vec<T>;
    fn tracks_mut (&mut self) -> &mut Vec<T>;
}

impl<T: ArrangerTrackApi> HasTracks<T> for Vec<T> {
    fn tracks (&self) -> &Vec<T> {
        self
    }
    fn tracks_mut (&mut self) -> &mut Vec<T> {
        self
    }
}

pub trait ArrangerTracksApi<T: ArrangerTrackApi>: HasTracks<T> {
    fn track_add (&mut self, name: Option<&str>, color: Option<ItemPalette>)-> Usually<&mut T>;
    fn track_del (&mut self, index: usize);
    fn track_default_name (&self) -> String {
        format!("T{}", self.tracks().len() + 1)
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

pub trait ArrangerTrackApi: HasPlayer + Send + Sync + Sized {
    /// Name of track
    fn name (&self) -> &Arc<RwLock<String>>;
    /// Preferred width of track column
    fn width (&self) -> usize;
    /// Preferred width of track column
    fn width_mut (&mut self) -> &mut usize;
    /// Identifying color of track
    fn color (&self) -> ItemPalette;

    fn longest_name (tracks: &[Self]) -> usize {
        tracks.iter().map(|s|s.name().read().unwrap().len()).fold(0, usize::max)
    }

    const MIN_WIDTH: usize = 6;

    fn width_inc (&mut self) {
        *self.width_mut() += 1;
    }

    fn width_dec (&mut self) {
        if self.width() > Self::MIN_WIDTH {
            *self.width_mut() -= 1;
        }
    }
}

/// Hosts the JACK callback for a collection of tracks
pub struct TracksAudio<'a, T: ArrangerTrackApi, H: HasTracks<T>>(
    // Track collection
    pub &'a mut H,
    /// Note buffer
    pub &'a mut Vec<u8>,
    /// Note chunk buffer
    pub &'a mut Vec<Vec<Vec<u8>>>,
    /// Marker
    pub PhantomData<T>,
);

impl<'a, T: ArrangerTrackApi, H: HasTracks<T>> Audio for TracksAudio<'a, T, H> {
    #[inline] fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        let model         = &mut self.0;
        let note_buffer   = &mut self.1;
        let output_buffer = &mut self.2;
        for track in model.tracks_mut().iter_mut() {
            if PlayerAudio(track.player_mut(), note_buffer, output_buffer).process(client, scope) == Control::Quit {
                return Control::Quit
            }
        }
        Control::Continue
    }
}
pub fn to_arranger_track_command (input: &TuiInput, t: usize, len: usize) -> Option<ArrangerCommand> {
    use ArrangerCommand::*;
    use ArrangerSelection as Selected;
    use ArrangerTrackCommand as Tracks;
    Some(match input.event() {
        key_pat!(Char('s')) => Select(Selected::Clip(t, 0)),
        key_pat!(Char('a')) => Select(if t > 0 { Selected::Track(t - 1) } else { Selected::Mix }),
        key_pat!(Char('d')) => Select(Selected::Track((t + 1) % len)),
        key_pat!(Char(',')) => Track(Tracks::Swap(t, t - 1)),
        key_pat!(Char('.')) => Track(Tracks::Swap(t, t + 1)),
        key_pat!(Char('<')) => Track(Tracks::Swap(t, t - 1)),
        key_pat!(Char('>')) => Track(Tracks::Swap(t, t + 1)),
        key_pat!(Delete)    => Track(Tracks::Delete(t)),
        //key_pat!(Char('c')) => Cmd::Track(Track::Color(t, ItemPalette::random())),
        _ => return None
    })
}
impl HasTracks<ArrangerTrack> for ArrangerTui {
    fn tracks (&self) -> &Vec<ArrangerTrack> {
        &self.tracks
    }
    fn tracks_mut (&mut self) -> &mut Vec<ArrangerTrack> {
        &mut self.tracks
    }
}
impl ArrangerTracksApi<ArrangerTrack> for ArrangerTui {
    fn track_add (&mut self, name: Option<&str>, color: Option<ItemPalette>)
        -> Usually<&mut ArrangerTrack>
    {
        let name = name.map_or_else(||self.track_default_name(), |x|x.to_string());
        let track = ArrangerTrack {
            width:  name.len() + 2,
            name:   Arc::new(name.into()),
            color:  color.unwrap_or_else(||ItemPalette::random()),
            player: PhrasePlayerModel::from(&self.clock),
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

