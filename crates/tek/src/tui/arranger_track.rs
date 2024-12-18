use crate::*;
pub fn to_arranger_track_command (input: &TuiInput, t: usize) -> Option<ArrangerCommand> {
    use KeyCode::{Char, Down, Left, Right, Delete};
    use ArrangerCommand      as Cmd;
    use ArrangerSelection    as Select;
    use ArrangerTrackCommand as Track;
    Some(match input.event() {
        key_pat!(Char('s')) => Cmd::Select(Select::Clip(t, 0)),
        key_pat!(Char('a')) => Cmd::Select(if t > 0 { Select::Track(t - 1) } else { Select::Mix }),
        key_pat!(Char('d')) => Cmd::Select(Select::Track(t + 1)),
        key_pat!(Char(',')) => Cmd::Track(Track::Swap(t, t - 1)),
        key_pat!(Char('.')) => Cmd::Track(Track::Swap(t, t + 1)),
        key_pat!(Char('<')) => Cmd::Track(Track::Swap(t, t - 1)),
        key_pat!(Char('>')) => Cmd::Track(Track::Swap(t, t + 1)),
        key_pat!(Delete)    => Cmd::Track(Track::Delete(t)),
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
