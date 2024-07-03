//#![feature(fn_traits)]
//#![feature(unboxed_closures)]
#![allow(macro_expanded_macro_exports_accessed_by_absolute_paths)]

extern crate clap;
extern crate jack;
extern crate crossterm;

pub mod cli;
pub mod config;
pub mod control;
pub mod core;
pub mod model;
pub mod view;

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
            Scene::new("Intro", vec![None,    Some(0), None, None]),
            Scene::new("Hook",  vec![Some(0), Some(0), None, None]),
        ];
        let jack = jack_run("tek", &app)?;
        let timebase = &state.timebase;
        let ppq = timebase.ppq() as usize;
        state.tracks = vec![

            Track::new("Drums", &jack.as_client(), Some(vec![
                Sampler::new("Sampler", Some(BTreeMap::from([
                    sample!(36, "Kick",  "/home/user/Lab/Music/pak/kik.wav"),
                    sample!(40, "Snare", "/home/user/Lab/Music/pak/sna.wav"),
                    sample!(44, "Hihat", "/home/user/Lab/Music/pak/chh.wav"),
                ])))?.boxed(),
                Plugin::lv2(
                    "Panagement",
                    "file:///home/user/.lv2/Auburn Sounds Panagement 2.lv2"
                )?.boxed(),
            ]), Some(vec![
                Phrase::new("4 kicks", ppq * 4, Some(phrase! {
                    00 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
                    04 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
                    08 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
                    12 * ppq/4 => MidiMessage::NoteOn { key: 36.into(), vel: 100.into() },
                })),
            ]))?,

            Track::new("Bass", &jack.as_client(), Some(vec![
                Plugin::lv2("Odin2", "file:///home/user/.lv2/Odin2.lv2")?.boxed(),
            ]), Some(vec![
                Phrase::new("Offbeat", ppq * 4, Some(phrase! {
                    00 * ppq/4 => MidiMessage::NoteOff { key: 40.into(), vel: 100.into() },
                    02 * ppq/4 => MidiMessage::NoteOn  { key: 40.into(), vel: 100.into() },
                    04 * ppq/4 => MidiMessage::NoteOff { key: 40.into(), vel: 100.into() },
                    06 * ppq/4 => MidiMessage::NoteOn  { key: 40.into(), vel: 100.into() },
                    08 * ppq/4 => MidiMessage::NoteOff { key: 40.into(), vel: 100.into() },
                    10 * ppq/4 => MidiMessage::NoteOn  { key: 40.into(), vel: 100.into() },
                    12 * ppq/4 => MidiMessage::NoteOff { key: 40.into(), vel: 100.into() },
                    14 * ppq/4 => MidiMessage::NoteOn  { key: 40.into(), vel: 100.into() },
                })),
            ]))?,

        ];
        state.track_cursor = 1;
        state.scene_cursor = 1;
        let client = jack.as_client();
        state.midi_in   = Some(client.register_port("midi-in", MidiIn)?);
        state.transport = Some(client.transport());
        state.playing   = Some(TransportState::Stopped);
        state.jack = Some(jack);
        Ok(())
    }))
}

#[derive(Default)]
pub struct App {
    pub xdg:          Option<Arc<XdgApp>>,
    pub jack:         Option<DynamicAsyncClient>,
    pub grid_mode:    bool,
    pub chain_mode:   bool,
    pub seq_mode:     bool,
    pub scenes:       Vec<Scene>,
    pub scene_cursor: usize,
    pub tracks:       Vec<Track>,
    pub track_cursor: usize,
    pub frame:        usize,
    pub modal:        Option<Box<dyn Component>>,
    pub section:      usize,
    pub entered:      bool,
    pub playing:      Option<TransportState>,
    pub transport:    Option<Transport>,
    pub timebase:     Arc<Timebase>,
    pub playhead:     usize,
    pub midi_in:      Option<Port<MidiIn>>,
    pub audio_outs:   Option<Vec<Port<AudioOut>>>,
    pub metronome:    bool,
    /// Range of notes to display
    pub note_start:  usize,
    /// Position of cursor within note range
    pub note_cursor: usize,
    /// PPQ per display unit
    pub time_zoom:   usize,
    /// Range of time steps to display
    pub time_start:  usize,
    /// Position of cursor within time range
    pub time_cursor: usize,
}

process!(App |self, client, scope| {
    let transport = self.transport.as_ref().unwrap().query().unwrap();
    self.playing  = Some(transport.state);
    self.playhead = transport.pos.frame() as usize;
    for Track {
        sequence, phrases, midi_out, monitoring, recording, ref mut notes_on, ..
    } in self.tracks.iter_mut() {
        if sequence.is_none() { continue }
        let phrase = phrases.get_mut(sequence.unwrap());
        if phrase.is_none() { continue }
        let phrase = phrase.unwrap();
        let frame  = scope.last_frame_time() as usize;
        let frames = scope.n_frames() as usize;
        let mut output: Vec<Option<Vec<Vec<u8>>>> = vec![None;frames];
        let transport = self.transport.as_ref().unwrap().query().unwrap();
        if Some(transport.state) != self.playing {
            all_notes_off(&mut output);
        }
        self.playing = Some(transport.state);
        // Play from phrase into output buffer
        if self.playing == Some(TransportState::Rolling) {
            phrase.process_out(
                &mut output,
                notes_on,
                &self.timebase,
                frame,
                frames
            );
        }
        // Play from input to monitor, and record into phrase.
        phrase.process_in(
            self.midi_in.as_ref().unwrap().iter(scope),
            notes_on,
            if *monitoring { Some(&mut output) } else { None },
            *recording && self.playing == Some(TransportState::Rolling),
            &self.timebase,
            frame,
        );
        write_output(&mut midi_out.writer(scope), &mut output, frames);
    }
    Control::Continue
});

impl App {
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
    pub fn chain (&self) -> Option<&Chain> {
        Some(&self.track()?.1.chain)
    }
    pub fn phrase_id (&self) -> Option<usize> {
        let (track_id, _) = self.track()?;
        let (_, scene) = self.scene()?;
        *scene.clips.get(track_id)?
    }
}
