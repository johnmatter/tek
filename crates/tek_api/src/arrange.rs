use crate::*;

pub struct Arrangement {
    /// JACK client handle (needs to not be dropped for standalone mode to work).
    pub jack:    Arc<RwLock<JackClient>>,
    /// Global timebase
    pub clock:   Arc<Clock>,
    /// Name of arranger
    pub name:    Arc<RwLock<String>>,
    /// Collection of phrases.
    pub phrases: Arc<RwLock<Vec<Phrase>>>,
    /// Collection of tracks.
    pub tracks:  Vec<ArrangementTrack>,
    /// Collection of scenes.
    pub scenes:  Vec<Scene>,
}

pub struct ArrangementTrack {
    /// Name of track
    pub name:   Arc<RwLock<String>>,
    /// Preferred width of track column
    pub width:  usize,
    /// Identifying color of track
    pub color:  ItemColor,
    /// The MIDI player for the track
    pub player: MIDIPlayer
}

impl Audio for Arrangement {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        for track in self.tracks.iter_mut() {
            track.player.process(client, scope);
        }
        Control::Continue
    }
}

impl Arrangement {
    fn is_stopped (&self) -> bool {
        *self.clock.playing.read().unwrap() == Some(TransportState::Stopped)
    }
}

#[derive(Clone)]
pub enum ArrangementCommand {
    New,
    Load,
    Save,
    ToggleViewMode,
    Delete,
    Activate,
    Increment,
    Decrement,
    ZoomIn,
    ZoomOut,
    Go(Direction),
    Edit(Option<Arc<RwLock<Phrase>>>),
    Scene(SceneCommand),
    Track(ArrangementTrackCommand),
    Clip(ArrangementClipCommand),
}

#[derive(Clone)]
pub enum ArrangementTrackCommand {
    Next,
    Prev,
    Add,
    Delete,
    MoveForward,
    MoveBack,
    RandomColor,
    SetSize(usize),
    SetZoom(usize),
}

#[derive(Clone)]
pub enum ArrangementClipCommand {
    Get(usize, usize),
    Put(usize, usize, Option<Arc<RwLock<Phrase>>>),
    Edit(Option<Arc<RwLock<Phrase>>>),
    SetLoop(bool),
}
