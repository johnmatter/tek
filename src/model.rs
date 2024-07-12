pub mod looper;
pub mod mixer;
pub mod phrase;
pub mod plugin;
pub mod sampler;
pub mod scene;
pub mod track;

pub use self::phrase::{Phrase, PhraseData};
pub use self::scene::Scene;
pub use self::track::Track;
pub use self::sampler::{Sampler, Sample, read_sample_data};
pub use self::mixer::Mixer;
pub use self::plugin::{Plugin, PluginKind, lv2::LV2Plugin};

use crate::{core::*, view::*};

pub struct App {
    /// Paths to user directories
    pub xdg:           Option<Arc<XdgApp>>,
    /// Main JACK client.
    pub jack:          Option<JackClient>,
    /// Map of external MIDI outs in the jack graph
    /// to internal MIDI ins of this app.
    pub midi_in:       Option<Arc<Port<MidiIn>>>,
    /// Names of ports to connect to main MIDI IN.
    pub midi_ins:      Vec<String>,
    /// Main audio outputs.
    pub audio_outs:    Vec<Arc<Port<Unowned>>>,
    /// JACK transport handle.
    pub transport:     Option<Transport>,
    /// Current transport state
    pub playing:       Option<TransportState>,
    /// Current position according to transport
    pub playhead:      usize,
    /// Position of T0 for this playback within global timeline
    pub play_started:  Option<(usize, usize)>,
    /// Current sample rate and tempo.
    pub timebase:      Arc<Timebase>,
    /// Display mode of arranger section
    pub arranger_mode: bool,
    /// Display mode of chain section
    pub chain_mode:    bool,
    /// Display mode of sequencer seciton
    pub seq_mode:      bool,
    /// Display buffer for sequencer
    pub seq_buf:       BufferedSequencerView,
    /// Optional modal dialog
    pub modal:         Option<Box<dyn Component>>,
    /// Currently focused section
    pub section:       AppSection,
    /// Whether the section is focused
    pub entered:       bool,
    /// Current frame
    pub metronome:     bool,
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
    /// Number of frames requested by process callback
    pub chunk_size:    usize,
    /// Quantization factor
    pub quant:         usize,
    /// Init callbacks called once after root JACK client has activated.
    pub callbacks:     Vec<Box<dyn (FnOnce(Arc<RwLock<Self>>)->Usually<()>) + Send + Sync>>
}

impl App {
    pub fn new () -> Usually<Self> {
        let xdg = Arc::new(microxdg::XdgApp::new("tek")?);
        let first_run = crate::config::AppPaths::new(&xdg)?.should_create();
        let jack = JackClient::Inactive(Client::new("tek", ClientOptions::NO_START_SERVER)?.0);
        let transport = jack.transport();
        Ok(Self {
            arranger_mode: false,
            audio_outs: vec![],
            callbacks: vec![],
            chain_mode: false,
            chunk_size: 0,
            entered: true,
            jack: Some(jack),
            metronome: false,
            midi_in: None,
            midi_ins: vec![],
            modal: first_run.then(||crate::config::SetupModal(Some(xdg.clone())).boxed()),
            note_cursor: 0,
            note_start: 2,
            play_started: None,
            playhead: 0,
            playing: None,
            quant: 24,
            scene_cursor: 1,
            scenes: vec![],
            section: AppSection::default(),
            seq_mode: false,
            seq_buf: BufferedSequencerView::new(96, 16384),
            time_cursor: 0,
            timebase: Arc::new(Timebase::default()),
            track_cursor: 1,
            tracks: vec![],
            transport: Some(transport),
            xdg: Some(xdg),
        })
    }
}
process!(App |self, _client, scope| {
    let (
        reset, current_frames, current_usecs, next_usecs, period_usecs
    ) = self.update_time(&scope);
    for track in self.tracks.iter_mut() {
        track.process(
            self.midi_in.as_ref().map(|p|p.iter(&scope)),
            &self.timebase,
            self.playing,
            self.play_started,
            self.quant,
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
    pub fn update_time (&mut self, scope: &ProcessScope) -> (bool, usize, usize, usize, f64) {
        let CycleTimes {
            current_frames,
            current_usecs,
            next_usecs,
            period_usecs
        } = scope.cycle_times().unwrap();
        self.chunk_size = scope.n_frames() as usize;
        let transport = self.transport.as_ref().unwrap().query().unwrap();
        self.playhead = transport.pos.frame() as usize;
        let mut reset = false;
        if self.playing != Some(transport.state) {
            match transport.state {
                TransportState::Rolling => {
                    self.play_started = Some((
                        current_frames as usize,
                        current_usecs  as usize,
                    ));
                },
                TransportState::Stopped => {
                    self.play_started = None;
                    reset = true;
                },
                _ => {}
            }
        }
        self.playing = Some(transport.state);
        (
            reset, current_frames as usize, current_usecs as usize, next_usecs as usize, period_usecs as f64
        )
    }
    pub fn toggle_play (&mut self) -> Usually<()> {
        self.playing = match self.playing.expect("1st frame has not been processed yet") {
            TransportState::Stopped => {
                self.transport.as_ref().unwrap().start()?;
                Some(TransportState::Starting)
            },
            _ => {
                self.transport.as_ref().unwrap().stop()?;
                self.transport.as_ref().unwrap().locate(0)?;
                Some(TransportState::Stopped)
            },
        };
        Ok(())
    }
}

#[derive(PartialEq, Clone, Copy)]
pub enum AppSection { Transport, Arranger, Sequencer, Chain, }
impl Default for AppSection { fn default () -> Self { Self::Arranger } }
impl AppSection {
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
