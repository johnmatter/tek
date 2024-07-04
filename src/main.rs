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
            Scene::new("Verse",  vec![None,    Some(0), None, None]),
            Scene::new("Chorus", vec![None,    Some(0), None, None]),
            Scene::new("Bridge", vec![None,    Some(0), None, None]),
            Scene::new("Outro",  vec![None,    Some(0), None, None]),
        ];
        let jack     = jack_run("tek", &app)?;
        let client   = jack.as_client();
        let timebase = &state.timebase;
        let ppq      = timebase.ppq() as usize;
        state.tracks[0].sequence = Some(0);
        state.tracks[1].sequence = Some(0);
        state.track_cursor = 1;
        state.scene_cursor = 1;
        state.note_start   = 12;
        state.time_zoom    = 12;
        state.midi_in   = Some(client.register_port("midi-in", MidiIn)?);
        state.transport = Some(client.transport());
        state.playing   = Some(TransportState::Stopped);
        state.jack      = Some(jack);

        let drums = state.add_track(Some("Drums"))?;
        drums.add_device(Sampler::new("Sampler", Some(BTreeMap::from([
            sample!(36, "Kick",  "/home/user/Lab/Music/pak/kik.wav"),
            sample!(40, "Snare", "/home/user/Lab/Music/pak/sna.wav"),
            sample!(44, "Hihat", "/home/user/Lab/Music/pak/chh.wav"),
        ])))?);
        drums.add_device(Plugin::lv2(
            "Panagement",
            "file:///home/user/.lv2/Auburn Sounds Panagement 2.lv2"
        )?);

        drums.add_phrase("4 kicks", ppq * 4, Some(phrase! {
            00 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
            04 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
            08 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
            12 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
        }));
        drums.add_phrase("D-Beat", ppq * 4, Some(phrase! {
            00 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
            04 * ppq/4 => MidiMessage::NoteOn { key: 40.into(), vel: 100.into() },
            08 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
            10 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
            12 * ppq/4 => MidiMessage::NoteOn { key: 40.into(), vel: 100.into() },
        }));
        drums.add_phrase("Garage", ppq * 4, Some(phrase! {
            00 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
            04 * ppq/4 => MidiMessage::NoteOn { key: 40.into(), vel: 100.into() },
            11 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
            12 * ppq/4 => MidiMessage::NoteOn { key: 40.into(), vel: 100.into() },
        }));

        let bass = state.add_track(Some("Bass"))?;
        bass.add_device(Plugin::lv2("Odin2", "file:///home/user/.lv2/Odin2.lv2")?);
        bass.add_phrase("Offbeat", ppq * 4, Some(phrase! {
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
    let mut send_all_notes_off = false;
    if Some(transport.state) != self.playing {
        send_all_notes_off = true;
    }
    self.playing  = Some(transport.state);
    self.playhead = transport.pos.frame() as usize;
    let frame     = scope.last_frame_time() as usize;
    let frames    = scope.n_frames() as usize;
    for track in self.tracks.iter_mut() {
        // Output buffer
        let mut output: Vec<Option<Vec<Vec<u8>>>> = vec![None;frames];
        if send_all_notes_off { all_notes_off(&mut output); }
        // For highlighting keys
        let mut notes_on = vec![false;128];
        // Need to be borrowed outside the if
        let recording  = track.recording;
        let monitoring = track.monitoring;
        // If there's an active phrase, play/record
        if let Some(phrase) = track.phrase_mut() {
            // Play from phrase into output buffer
            if self.playing == Some(TransportState::Rolling) {
                phrase.process_out(
                    &mut output,
                    &mut notes_on,
                    &self.timebase,
                    frame,
                    frames
                );
            }
            // Play from input to monitor, and record into phrase.
            phrase.process_in(
                self.midi_in.as_ref().unwrap().iter(scope),
                &mut notes_on,
                if monitoring { Some(&mut output) } else { None },
                recording && self.playing == Some(TransportState::Rolling),
                &self.timebase,
                frame,
            );
        }
        track.notes_on = notes_on;
        write_output(&mut track.midi_out.writer(scope), &mut output, frames);
    }
    Control::Continue
});

impl App {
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
    pub fn add_track (&mut self, name: Option<&str>) -> Usually<&mut Track> {
        let name = name.ok_or_else(||format!("Track {}", self.tracks.len() + 1))?;
        self.tracks.push(Track::new(&name, self.jack.as_ref().unwrap().as_client(), None, None)?);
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
