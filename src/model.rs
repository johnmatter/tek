pub mod looper;
pub mod mixer;
pub mod phrase;
pub mod plugin;
pub mod sampler;
pub mod scene;
pub mod track;

pub use self::phrase::Phrase;
pub use self::scene::Scene;
pub use self::track::Track;
pub use self::sampler::{Sampler, Sample, read_sample_data};
pub use self::mixer::Mixer;
pub use self::plugin::{Plugin, PluginKind, lv2::LV2Plugin};

use crate::core::*;

pub struct App {
    /// Paths to user directories
    pub xdg:           Option<Arc<XdgApp>>,
    /// Main JACK client.
    pub jack:          Option<JackClient>,
    /// Map of external MIDI outs in the jack graph
    /// to internal MIDI ins of this app.
    pub midi_in:       Option<Port<MidiIn>>,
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
    /// PPQ per display unit
    pub time_zoom:     usize,
    /// Range of time steps to display
    pub time_start:    usize,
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
            time_cursor: 0,
            time_start: 0,
            time_zoom: 12,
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
    ) = self.process_update_time(&scope);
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
    pub fn connect_to_midi_ins (&mut self, ports: &[&str]) -> Usually<&mut Self> {
        let client = self.client();
        let midi_in = client.register_port("midi-in", MidiIn)?;
        ports
            .iter()
            .map(|name|client
                .ports(Some(name), None, PortFlags::empty())
                .iter()
                .map(|name|{
                    if let Some(port) = client.port_by_name(name) {
                        client.connect_ports(&port, &midi_in)?;
                    }
                    Ok(())
                })
                .collect::<Usually<()>>())
            .collect::<Usually<()>>()?;
        self.midi_in = Some(midi_in);
        Ok(self)
    }
    pub fn activate (mut self, init: Option<impl FnOnce(&Arc<RwLock<Self>>)->Usually<()>>) -> Usually<Arc<RwLock<Self>>> {
        let jack = self.jack.take().expect("no jack client");
        let app = Arc::new(RwLock::new(self));
        app.write().unwrap().jack = Some(jack.activate(&app.clone(), Self::process)?);
        if let Some(init) = init { init(&app)?; }
        Ok(app)
    }
    pub fn process (state: &Arc<RwLock<Self>>, client: &Client, scope: &ProcessScope) -> Control {
        state.write().unwrap().process(client, scope)
    }
    pub fn process_update_time (&mut self, scope: &ProcessScope) -> (bool, usize, usize, usize, f64) {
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
    pub fn audio_out (&self, index: usize) -> Option<Arc<Port<Unowned>>> {
        self.audio_outs.get(index).map(|x|x.clone())
    }
    pub fn client (&self) -> &Client {
        self.jack.as_ref().unwrap().client()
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
    pub fn new_track_name (&self) -> String {
        format!("Track {}", self.tracks.len() + 1)
    }
    pub fn add_track (
        &mut self,
        name: Option<&str>,
    ) -> Usually<&mut Track> {
        let name = name.ok_or_else(||self.new_track_name())?;
        self.tracks.push(Track::new(&name, None, None)?);
        self.track_cursor = self.tracks.len();
        Ok(&mut self.tracks[self.track_cursor - 1])
    }
    pub fn add_track_with_cb (
        &mut self,
        name: Option<&str>,
        init: impl FnOnce(&Client, &mut Track)->Usually<()>,
    ) -> Usually<&mut Track> {
        let name = name.ok_or_else(||self.new_track_name())?;
        let mut track = Track::new(&name, None, None)?;
        init(self.client(), &mut track)?;
        self.tracks.push(track);
        self.track_cursor = self.tracks.len();
        Ok(&mut self.tracks[self.track_cursor - 1])
    }
    pub fn track (&self) -> Option<(usize, &Track)> {
        match self.track_cursor { 0 => None, _ => {
            let id = self.track_cursor as usize - 1;
            self.tracks.get(id).map(|t|(id, t))
        } }
    }
    pub fn track_mut (&mut self) -> Option<(usize, &mut Track)> {
        match self.track_cursor { 0 => None, _ => {
            let id = self.track_cursor as usize - 1;
            self.tracks.get_mut(id).map(|t|(id, t)) 
        } }
    }
    pub fn new_scene_name (&self) -> String {
        format!("Scene {}", self.scenes.len() + 1)
    }
    pub fn add_scene (&mut self, name: Option<&str>) -> Usually<&mut Scene> {
        let name = name.ok_or_else(||self.new_scene_name())?;
        self.scenes.push(Scene::new(&name, vec![]));
        self.scene_cursor = self.scenes.len();
        Ok(&mut self.scenes[self.scene_cursor - 1])
    }
    pub fn add_scene_with_clips (
        &mut self,
        name: Option<&str>, 
        clips: &[Option<usize>]
    ) -> Usually<&mut Scene> {
        let name = name.ok_or_else(||self.new_scene_name())?;
        self.scenes.push(Scene::new(&name, Vec::from(clips)));
        self.scene_cursor = self.scenes.len();
        Ok(&mut self.scenes[self.scene_cursor - 1])
    }
    pub fn scene (&self) -> Option<(usize, &Scene)> {
        match self.scene_cursor { 0 => None, _ => {
            let id = self.scene_cursor as usize - 1;
            self.scenes.get(id).map(|t|(id, t))
        } }
    }
    pub fn scene_mut (&mut self) -> Option<(usize, &mut Scene)> {
        match self.scene_cursor { 0 => None, _ => {
            let id = self.scene_cursor as usize - 1;
            self.scenes.get_mut(id).map(|t|(id, t))
        } }
    }
    pub fn phrase (&self) -> Option<&Phrase> {
        let (track_id, track) = self.track()?;
        let (_, scene) = self.scene()?;
        track.phrases.get((*scene.clips.get(track_id)?)?)
    }
    pub fn phrase_mut (&mut self) -> Option<&mut Phrase> {
        let (track_id, _) = self.track()?;
        let (_, scene) = self.scene()?;
        let clip = (*scene.clips.get(track_id)?)?;
        self.track_mut()?.1.phrases.get_mut(clip)
    }
    pub fn phrase_id (&self) -> Option<usize> {
        let (track_id, _) = self.track()?;
        let (_, scene) = self.scene()?;
        *scene.clips.get(track_id)?
    }

    pub fn selection <'a> (&'a self) -> Selection<'a> {
        let track_id = if self.track_cursor == 0 { None } else { Some(self.track_cursor - 1) };
        let track = (&track_id).map(|id|self.tracks.get(id)).flatten();
        let scene_id = if self.scene_cursor == 0 { None } else { Some(self.scene_cursor - 1) };
        let scene = (&scene_id).map(|id|self.scenes.get(id)).flatten();
        let phrase_id = if let (Some(scene), Some(id)) = (scene, track_id) {
            if let Some(Some(id)) = scene.clips.get(id) {
                Some(*id)
            } else {
                None
            }
        } else {
            None
        };
        let phrase = if let (Some(id), Some(track)) = (phrase_id, track) {
            track.phrases.get(id)
        } else {
            None
        };
        Selection {
            track_id,
            track,
            scene_id,
            scene,
            phrase_id,
            phrase
        }
    }

    //pub fn selection_mut <'a> (&'a mut self) -> SelectionMut<'a> {
        //let track_id = if self.track_cursor == 0 { None } else { Some(self.track_cursor - 1) };
        //let track = (&track_id).map(|id|self.tracks.get_mut(id)).flatten();
        //let scene_id = if self.scene_cursor == 0 { None } else { Some(self.scene_cursor - 1) };
        //let scene = (&scene_id).map(|id|self.scenes.get_mut(id)).flatten();
        //let phrase_id = if let (Some(scene), Some(id)) = (scene, track_id) {
            //if let Some(Some(id)) = scene.clips.get_mut(id) {
                //Some(*id)
            //} else {
                //None
            //}
        //} else {
            //None
        //};
        //let phrase = if let (Some(id), Some(track)) = (phrase_id, track) {
            //track.phrases.get_mut(id)
        //} else {
            //None
        //};
        //SelectionMut {
            //track_id,
            //track,
            //scene_id,
            //scene,
            //phrase_id,
            //phrase
        //}
    //}
}

struct Selection<'a> {
    pub track_id:  Option<usize>,
    pub track:     Option<&'a Track>,
    pub scene_id:  Option<usize>,
    pub scene:     Option<&'a Scene>,
    pub phrase_id: Option<usize>,
    pub phrase:    Option<&'a Phrase>,
}

struct SelectionMut<'a> {
    pub track_id:  Option<usize>,
    pub track:     Option<&'a mut Track>,
    pub scene_id:  Option<usize>,
    pub scene:     Option<&'a mut Scene>,
    pub phrase_id: Option<usize>,
    pub phrase:    Option<&'a mut Phrase>,
}

#[derive(PartialEq, Clone, Copy)]
pub enum AppSection {
    Arranger,
    Sequencer,
    Chain,
}
impl Default for AppSection {
    fn default () -> Self {
        Self::Arranger
    }
}
impl AppSection {
    pub fn prev (&mut self) {
        *self = match self {
            Self::Arranger => Self::Chain,
            Self::Sequencer => Self::Arranger,
            Self::Chain => Self::Sequencer,
        }
    }
    pub fn next (&mut self) {
        *self = match self {
            Self::Arranger => Self::Sequencer,
            Self::Sequencer => Self::Chain,
            Self::Chain => Self::Arranger,
        }
    }
}
