use crate::*;

impl JackApi for TransportTui {
    fn jack (&self) -> &Arc<RwLock<JackClient>> {
        &self.jack
    }
}
impl JackApi for SequencerTui {
    fn jack (&self) -> &Arc<RwLock<JackClient>> {
        &self.jack
    }
}
impl JackApi for ArrangerTui {
    fn jack (&self) -> &Arc<RwLock<JackClient>> {
        &self.jack
    }
}

impl Audio for SequencerTui {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        self.model.process(client, scope)
    }
}
impl Audio for ArrangerTui {
    #[inline] fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        if TracksAudio(
            &mut self.app.tracks,
            &mut self.app.note_buf,
            &mut self.app.midi_buf,
            Default::default(),
        ).process(client, scope) == Control::Quit {
            return Control::Quit
        }
        // FIXME: one of these per playing track
        if let ArrangerSelection::Clip(t, s) = self.selected {
            let phrase = self.scenes().get(s).map(|scene|scene.clips.get(t));
            if let Some(Some(Some(phrase))) = phrase {
                if let Some(track) = self.tracks().get(t) {
                    if let Some((ref started_at, Some(ref playing))) = track.player.phrase {
                        let phrase = phrase.read().unwrap();
                        if *playing.read().unwrap() == *phrase {
                            let pulse = self.current().pulse.get();
                            let start = started_at.pulse.get();
                            let now   = (pulse - start) % phrase.length as f64;
                            self.editor.now.set(now);
                            return Control::Continue
                        }
                    }
                }
            }
        }
        self.editor.now.set(0.);
        return Control::Continue
    }
}

impl ClockApi for ArrangerTui {
    fn timebase (&self) -> &Arc<Timebase> {
        &self.current.timebase
    }
    fn quant (&self) -> &Quantize {
        &self.quant
    }
    fn sync (&self) -> &LaunchSync {
        &self.sync
    }
}

impl PlayheadApi for ArrangerTui {
    fn current (&self) -> &Instant {
        &self.current
    }
    fn transport (&self) -> &jack::Transport {
        &self.transport
    }
    fn playing (&self) -> &RwLock<Option<TransportState>> {
        &self.playing
    }
    fn started (&self) -> &RwLock<Option<(usize, usize)>> {
        &self.started
    }
}

impl Audio for TransportTui {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        PlayheadAudio(self).process(client, scope)
    }
}


impl ClockApi for TransportTui {
    fn timebase (&self) -> &Arc<Timebase> {
        &self.current.timebase
    }
    fn quant (&self) -> &Quantize {
        &self.quant
    }
    fn sync (&self) -> &LaunchSync {
        &self.sync
    }
}

impl PlayheadApi for TransportTui {
    fn current (&self) -> &Instant {
        &self.current
    }
    fn transport (&self) -> &jack::Transport {
        &self.transport
    }
    fn playing (&self) -> &RwLock<Option<TransportState>> {
        &self.playing
    }
    fn started (&self) -> &RwLock<Option<(usize, usize)>> {
        &self.started
    }
}


impl MidiInputApi for SequencerTui {
    fn midi_ins(&self) -> &Vec<Port<jack::MidiIn>> {
        todo!()
    }
    fn midi_ins_mut(&self) -> &mut Vec<Port<jack::MidiIn>> {
        todo!()
    }
    fn recording(&self) -> bool {
        todo!()
    }
    fn recording_mut(&mut self) -> &mut bool {
        todo!()
    }
    fn monitoring(&self) -> bool {
        todo!()
    }
    fn monitoring_mut(&mut self) -> &mut bool {
        todo!()
    }
    fn overdub(&self) -> bool {
        todo!()
    }
    fn overdub_mut(&mut self) -> &mut bool {
        todo!()
    }
    fn notes_in(&self) -> &Arc<RwLock<[bool; 128]>> {
        todo!()
    }
}

impl MidiOutputApi for SequencerTui {
    fn midi_outs (&self) -> &Vec<Port<jack::MidiOut>> {
        todo!()
    }
    fn midi_outs_mut (&mut self) -> &mut Vec<Port<jack::MidiOut>> {
        todo!()
    }
    fn midi_note (&mut self) -> &mut Vec<u8> {
        todo!()
    }
    fn notes_out (&self) -> &Arc<RwLock<[bool; 128]>> {
        todo!()
    }
}

impl ClockApi for SequencerTui {
    fn timebase (&self) -> &Arc<Timebase> {
        todo!()
    }
    fn quant (&self) -> &Quantize {
        todo!()
    }
    fn sync (&self) -> &LaunchSync {
        todo!()
    }
}

impl PlayheadApi for SequencerTui {
    fn current(&self) -> &Instant {
        todo!()
    }
    fn transport(&self) -> &Transport {
        todo!()
    }
    fn playing(&self) -> &RwLock<Option<TransportState>> {
        todo!()
    }
    fn started(&self) -> &RwLock<Option<(usize, usize)>> {
        todo!()
    }
}

impl PlayerApi for SequencerTui {}
