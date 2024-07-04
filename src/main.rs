//#![feature(fn_traits)]
//#![feature(unboxed_closures)]
#![allow(macro_expanded_macro_exports_accessed_by_absolute_paths)]

extern crate clap;
extern crate jack as _jack;
extern crate crossterm;

pub mod cli;
pub mod config;
pub mod control;
pub mod core;
pub mod model;
pub mod view;
pub mod jack;

use crate::{core::*, model::*};

pub fn main () -> Usually<()> {
    App::default().run(Some(|app: Arc<Mutex<App>>|{
        let mut state = app.lock().unwrap();
        let xdg = Arc::new(microxdg::XdgApp::new("tek")?);
        state.xdg = Some(xdg.clone());
        if crate::config::AppPaths::new(&xdg)?.should_create() {
            state.modal = Some(Box::new(crate::config::SetupModal(Some(xdg.clone()))));
        }
        state.scenes = vec![
            Scene::new("Intro",  vec![None,    Some(0), None, None]),
            Scene::new("Hook",   vec![Some(0), Some(0), None, None]),
            Scene::new("Verse",  vec![Some(1), Some(0), None, None]),
            Scene::new("Chorus", vec![Some(0), Some(0), None, None]),
            Scene::new("Bridge", vec![Some(2), Some(0), None, None]),
            Scene::new("Outro",  vec![None,    Some(0), None, None]),
        ];
        let jack     = jack_run("tek", &app)?;
        let client   = jack.as_client();
        let timebase = &state.timebase;
        let ppq      = timebase.ppq() as usize;
        state.track_cursor = 1;
        state.scene_cursor = 1;
        state.note_start   = 12;
        state.time_zoom    = 12;
        state.transport    = Some(client.transport());
        state.playing      = Some(TransportState::Stopped);
        state.midi_in      = Some(client.register_port("midi-in", MidiIn)?);
        state.jack         = Some(jack);

        state.add_track_with_cb(Some("Drums"), |client: &Client, track: &mut Track|{

            track.add_device_with_cb(Sampler::new("Sampler", Some(BTreeMap::from([
                sample!(36, "Kick",  "/home/user/Lab/Music/pak/kik.wav"),
                sample!(40, "Snare", "/home/user/Lab/Music/pak/sna.wav"),
                sample!(44, "Hihat", "/home/user/Lab/Music/pak/chh.wav"),
            ])))?, |track: &Track, device: &mut JackDevice|{
                client.connect_ports(
                    &track.midi_out, &device.midi_ins()?[0]
                )?;
                Ok(())
            })?;

            track.add_device_with_cb(Plugin::lv2(
                "Panagement",
                "file:///home/user/.lv2/Auburn Sounds Panagement 2.lv2"
            )?, |track: &Track, device: &mut JackDevice|{
                client.connect_ports(
                    &track.devices[0].audio_outs()?[0], &device.audio_ins()?[0]
                )?;
                let output_left = client
                    .ports(Some("Komplete.+:playback_FL"), None, PortFlags::empty())
                    .get(0)
                    .map(|name|client.port_by_name(&name))
                    .flatten();
                if let Some(output_left) = output_left {
                    client.connect_ports(&device.audio_outs()?[0], &output_left)?;
                }
                let output_right = client
                    .ports(Some("Komplete.+:playback_FR"), None, PortFlags::empty())
                    .get(0)
                    .map(|name|client.port_by_name(&name))
                    .flatten();
                if let Some(output_right) = output_right {
                    client.connect_ports(&device.audio_outs()?[0], &output_right)?;
                }
                Ok(())
            })?;

            track.sequence = Some(1); // FIXME

            track.add_phrase("4 kicks", ppq * 4, Some(phrase! {
                00 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
                04 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
                08 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
                12 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
            }));
            track.add_phrase("D-Beat", ppq * 4, Some(phrase! {
                00 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
                04 * ppq/4 => MidiMessage::NoteOn { key: 40.into(), vel: 100.into() },
                08 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
                10 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
                12 * ppq/4 => MidiMessage::NoteOn { key: 40.into(), vel: 100.into() },
            }));
            track.add_phrase("Garage", ppq * 4, Some(phrase! {
                00 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
                04 * ppq/4 => MidiMessage::NoteOn { key: 40.into(), vel: 100.into() },
                11 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
                12 * ppq/4 => MidiMessage::NoteOn { key: 40.into(), vel: 100.into() },
            }));
            Ok(())
        })?;

        state.add_track_with_cb(Some("Bass"), |_client: &Client, track: &mut Track|{
            track.add_device(Plugin::lv2("Odin2", "file:///home/user/.lv2/Odin2.lv2")?)?;
            track.sequence = Some(0); // FIXME
            //client.connect_ports(&track.midi_out, &track.devices[0].midi_ins()?[0])?;
            //let output_left = client.ports(Some(".+:playback_FL"), None, PortFlags::empty());
            //if let Some(
                //output_left
            //) = output_left.get(0).map(|name|client.port_by_name(&name)).flatten() {
                //client.connect_ports(
                    //&track.devices[0].audio_outs()?[0], &output_left
                //)?;
            //}
            //let output_right = client.ports(Some(".+:playback_FR"), None, PortFlags::empty());
            //if let Some(
                //output_right
            //) = output_right.get(0).map(|name|client.port_by_name(&name)).flatten() {
                //client.connect_ports(
                    //&track.devices[0].audio_outs()?[1], &output_right
                //)?;
            //}
            track.add_phrase("Offbeat", ppq * 4, Some(phrase! {
                00 * ppq/4 => MidiMessage::NoteOff { key: 40.into(), vel: 100.into() },
                02 * ppq/4 => MidiMessage::NoteOn  { key: 40.into(), vel: 100.into() },
                04 * ppq/4 => MidiMessage::NoteOff { key: 40.into(), vel: 100.into() },
                06 * ppq/4 => MidiMessage::NoteOn  { key: 40.into(), vel: 100.into() },
                08 * ppq/4 => MidiMessage::NoteOff { key: 40.into(), vel: 100.into() },
                10 * ppq/4 => MidiMessage::NoteOn  { key: 40.into(), vel: 100.into() },
                12 * ppq/4 => MidiMessage::NoteOff { key: 40.into(), vel: 100.into() },
                14 * ppq/4 => MidiMessage::NoteOn  { key: 40.into(), vel: 100.into() },
            }));
            Ok(())
        })?;

        Ok(())
    }))
}

#[derive(Default)]
pub struct App {
    /// Paths to user directories
    pub xdg:          Option<Arc<XdgApp>>,
    /// Main JACK client.
    pub jack:         Option<DynamicAsyncClient>,
    /// Main MIDI controller.
    pub midi_in:      Option<Port<MidiIn>>,
    /// Main audio outputs.
    pub audio_outs:   Option<Vec<Port<AudioOut>>>,
    /// JACK transport handle.
    pub transport:    Option<Transport>,
    /// Transport status
    pub playing:      Option<TransportState>,
    /// Current transport position
    pub playhead:     usize,
    /// Current sample rate and tempo.
    pub timebase:     Arc<Timebase>,
    /// Display mode of grid section
    pub grid_mode:    bool,
    /// Display mode of chain section
    pub chain_mode:   bool,
    /// Display mode of sequencer seciton
    pub seq_mode:     bool,
    /// Optional modal dialog
    pub modal:        Option<Box<dyn Component>>,
    /// Currently focused section
    pub section:      usize,
    /// Whether the section is focused
    pub entered:      bool,
    /// Current frame
    pub metronome:    bool,
    /// Display position of cursor within note range
    pub note_cursor:  usize,
    /// Range of notes to display
    pub note_start:   usize,
    /// Display position of cursor within time range
    pub time_cursor:  usize,
    /// PPQ per display unit
    pub time_zoom:    usize,
    /// Range of time steps to display
    pub time_start:   usize,
    /// Focused scene+1, 0 is track list
    pub scene_cursor: usize,
    /// Collection of scenes
    pub scenes:       Vec<Scene>,
    /// Focused track+1, 0 is scene list
    pub track_cursor: usize,
    /// Collection of tracks
    pub tracks:       Vec<Track>,
}
process!(App |self, _client, scope| {
    let transport = self.transport.as_ref().unwrap().query().unwrap();
    let mut panic = false;
    if Some(transport.state) != self.playing {
        panic = true;
    }
    self.playing  = Some(transport.state);
    self.playhead = transport.pos.frame() as usize;
    let frame  = scope.last_frame_time() as usize;
    let frames = scope.n_frames() as usize;
    for track in self.tracks.iter_mut() {
        track.process(
            self.midi_in.as_ref().unwrap().iter(scope),
            &self.timebase,
            self.playing,
            &scope,
            frame,
            frames,
            panic,
        );
    }
    Control::Continue
});
impl App {
    pub fn client (&self) -> &Client {
        self.jack.as_ref().unwrap().as_client()
    }
    pub fn connect_ports <A: ::_jack::PortSpec, B: ::_jack::PortSpec> (
        &self, a: &Port<A>, b: &Port<B>
    ) -> Usually<()> {
        Ok(self.client().connect_ports(a, b)?)
    }
    pub fn toggle_play (&mut self) -> Usually<()> {
        self.playing = match self.playing.expect("after jack init") {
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
    pub fn add_scene (&mut self, name: Option<&str>) -> Usually<&mut Scene> {
        let name = name.ok_or_else(||format!("Scene {}", self.scenes.len() + 1))?;
        self.scenes.push(Scene::new(&name, vec![]));
        self.scene_cursor = self.scenes.len();
        Ok(&mut self.scenes[self.scene_cursor - 1])
    }
    pub fn add_track (
        &mut self,
        name: Option<&str>,
    ) -> Usually<&mut Track> {
        let name = name.ok_or_else(||format!("Track {}", self.tracks.len() + 1))?;
        self.tracks.push(Track::new(&name, self.client(), None, None)?);
        self.track_cursor = self.tracks.len();
        Ok(&mut self.tracks[self.track_cursor - 1])
    }
    pub fn add_track_with_cb (
        &mut self,
        name: Option<&str>,
        init: impl Fn(&Client, &mut Track)->Usually<()>,
    ) -> Usually<&mut Track> {
        let name = name.ok_or_else(||format!("Track {}", self.tracks.len() + 1))?;
        let mut track = Track::new(&name, self.client(), None, None)?;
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
    pub fn phrase_id (&self) -> Option<usize> {
        let (track_id, _) = self.track()?;
        let (_, scene) = self.scene()?;
        *scene.clips.get(track_id)?
    }
    pub fn connect_tracks (&self) -> Usually<()> {
        //let (client, _status) = Client::new(
            //&format!("{}-init", &self.name), ClientOptions::NO_START_SERVER
        //)?;
        //let midi_ins = client.ports(Some(midi_in), None, PortFlags::IS_OUTPUT);
        //let audio_outs: Vec<Vec<String>> = audio_outs.iter()
            //.map(|pattern|client.ports(Some(pattern), None, PortFlags::IS_INPUT))
            //.collect();
        //for (i, sequencer) in self.tracks.iter().enumerate() {
            //for sequencer_midi_in in sequencer.midi_ins()?.iter() {
                //for midi_in in midi_ins.iter() {
                    //client.connect_ports_by_name(&midi_in, &sequencer_midi_in)?;
                //}
            //}
            //let chain: &Chain = &self.tracks[i].chain;
            //for port in sequencer.midi_outs()?.iter() {
                //for midi_in in chain.midi_ins()?.iter() {
                    //client.connect_ports_by_name(&port, &midi_in)?;
                //}
            //}
            //for (j, port) in chain.audio_outs()?.iter().enumerate() {
                //for audio_out in audio_outs[j % audio_outs.len()].iter() {
                    //client.connect_ports_by_name(&port, &audio_out)?;
                //}
            //}
        //}
        Ok(())
    }
}
