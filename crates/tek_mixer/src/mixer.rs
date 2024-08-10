use crate::*;

pub struct Mixer {
    pub name:            String,
    pub tracks:          Vec<Track>,
    pub selected_track:  usize,
    pub selected_column: usize,
}

impl Mixer {
    pub fn new (name: &str) -> Usually<Self> {
        let (client, _status) = Client::new(name, ClientOptions::NO_START_SERVER)?;
        Ok(Self {
            name: name.into(),
            selected_column: 0,
            selected_track:  1,
            tracks: vec![],
        })
    }
    pub fn track_add (&mut self, name: &str, channels: usize) -> Usually<&mut Self> {
        let track = Track::new(name)?;
        self.tracks.push(track);
        Ok(self)
    }
    pub fn track (&self) -> Option<&Track> {
        self.tracks.get(self.selected_track)
    }
}

process!(Mixer = process);

fn process (
    _: &mut Mixer,
    _: &Client,
    _: &ProcessScope
) -> Control {
    Control::Continue
}
