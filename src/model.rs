//! Application state.

pub mod looper;
pub mod mixer;
pub mod phrase;
pub mod plugin;
pub mod sampler;
pub mod scene;
pub mod track;
pub mod transport;

pub use self::phrase::{Phrase, PhraseData};
pub use self::scene::Scene;
pub use self::track::Track;
pub use self::sampler::{Sampler, Sample, read_sample_data};
pub use self::mixer::Mixer;
pub use self::plugin::{Plugin, PluginKind, lv2::LV2Plugin};
pub use self::transport::{TransportToolbar, TransportFocus};

use crate::{core::*, view::*};

pub struct App {
    /// Main JACK client.
    pub jack:          Option<JackClient>,
    /// Map of external MIDI outs in the jack graph
    /// to internal MIDI ins of this app.
    pub midi_in:       Option<Arc<Port<MidiIn>>>,
    /// Names of ports to connect to main MIDI IN.
    pub midi_ins:      Vec<String>,
    /// Display mode of arranger section
    pub arranger_mode: bool,
    /// Display mode of chain section
    pub chain_mode:    bool,
    /// Display mode of sequencer seciton
    pub seq_mode:      bool,
    /// Display buffer for sequencer
    pub seq_buf:       BufferedSequencerView,
    /// Optional modal dialog
    pub modal:         Option<Box<dyn Exit>>,
    /// Currently focused section
    pub section:       AppFocus,
    /// Whether the current focus section has input priority
    pub entered:       bool,
    /// Display position of cursor within note range
    pub note_cursor:   usize,
    /// Range of notes to display
    pub note_start:    usize,
    /// Display position of cursor within time range
    pub time_cursor:   usize,
    /// Focused scene+1, 0 is track list
    pub scene_cursor:  usize,
    /// Collection of scenes
    pub scenes:        Vec<Scene>,
    /// Focused track+1, 0 is scene list
    pub track_cursor:  usize,
    /// Collection of tracks
    pub tracks:        Vec<Track>,
    /// Paths to user directories
    xdg:               Option<Arc<XdgApp>>,
    /// Main audio outputs.
    pub audio_outs:    Vec<Arc<Port<Unowned>>>,
    /// Number of frames requested by process callback
    chunk_size:        usize,
    /// Transport model and view.
    pub transport: TransportToolbar,
}

impl App {
    pub fn new () -> Usually<Self> {
        let xdg = Arc::new(microxdg::XdgApp::new("tek")?);
        let first_run = crate::config::AppPaths::new(&xdg)?.should_create();
        let jack = JackClient::Inactive(Client::new("tek", ClientOptions::NO_START_SERVER)?.0);
        Ok(Self {
            transport: TransportToolbar::new(Some(jack.transport())),
            arranger_mode: false,
            audio_outs: vec![],
            chain_mode: false,
            chunk_size: 0,
            entered: true,
            jack: Some(jack),
            midi_in: None,
            midi_ins: vec![],
            note_cursor: 0,
            note_start: 2,
            scene_cursor: 1,
            scenes: vec![],
            section: AppFocus::default(),
            seq_mode: false,
            seq_buf: BufferedSequencerView::new(96, 16384),
            time_cursor: 0,
            track_cursor: 1,
            tracks: vec![],
            modal: first_run.then(
                ||Exit::boxed(crate::config::SetupModal(Some(xdg.clone()), false))
            ),
            xdg: Some(xdg),
        })
    }
}
process!(App |self, _client, scope| {
    let (
        reset, current_frames, chunk_size, current_usecs, next_usecs, period_usecs
    ) = self.transport.update(&scope);
    self.chunk_size = chunk_size;
    for track in self.tracks.iter_mut() {
        track.process(
            self.midi_in.as_ref().map(|p|p.iter(&scope)),
            &self.transport.timebase,
            self.transport.playing,
            self.transport.started,
            self.transport.quant,
            reset,
            &scope,
            (current_frames as usize, self.chunk_size),
            (current_usecs as usize, next_usecs.saturating_sub(current_usecs) as usize),
            period_usecs as f64
        );
    }
    Control::Continue
});
impl App {
    pub fn client (&self) -> &Client {
        self.jack.as_ref().unwrap().client()
    }
    pub fn audio_out (&self, index: usize) -> Option<Arc<Port<Unowned>>> {
        self.audio_outs.get(index).map(|x|x.clone())
    }
    pub fn with_midi_ins (mut self, names: &[&str]) -> Usually<Self> {
        self.midi_ins = names.iter().map(|x|x.to_string()).collect();
        Ok(self)
    }
    pub fn with_audio_outs (mut self, names: &[&str]) -> Usually<Self> {
        let client = self.client();
        self.audio_outs = names
            .iter()
            .map(|name|client
                .ports(Some(name), None, PortFlags::empty())
                .get(0)
                .map(|name|client.port_by_name(name)))
            .flatten()
            .filter_map(|x|x)
            .map(Arc::new)
            .collect();
        Ok(self)
    }
    pub fn activate (mut self, init: Option<impl FnOnce(&Arc<RwLock<Self>>)->Usually<()>>) -> Usually<Arc<RwLock<Self>>> {
        let jack = self.jack.take().expect("no jack client");
        let app = Arc::new(RwLock::new(self));
        app.write().unwrap().jack = Some(jack.activate(&app.clone(), |state, client, scope|{
            state.write().unwrap().process(client, scope)
        })?);
        if let Some(init) = init {
            init(&app)?;
        }
        Ok(app)
    }
}

#[derive(PartialEq, Clone, Copy)]
pub enum AppFocus { Transport, Arranger, Sequencer, Chain, }
impl Default for AppFocus { fn default () -> Self { Self::Arranger } }
impl AppFocus {
    pub fn prev (&mut self) {
        *self = match self {
            Self::Transport => Self::Chain,
            Self::Arranger  => Self::Transport,
            Self::Sequencer => Self::Arranger,
            Self::Chain     => Self::Sequencer,
        }
    }
    pub fn next (&mut self) {
        *self = match self {
            Self::Transport => Self::Arranger,
            Self::Arranger  => Self::Sequencer,
            Self::Sequencer => Self::Chain,
            Self::Chain     => Self::Transport,
        }
    }
}
