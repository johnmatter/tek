use crate::*;

impl JackApi for ArrangerTui {
    fn jack (&self) -> &Arc<RwLock<JackClient>> {
        &self.jack
    }
}

impl Audio for ArrangerTui {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        TracksAudio(
            &mut self.app.tracks,
            &mut self.app.note_buf,
            &mut self.app.midi_buf,
            Default::default(),
        ).process(client, scope)
    }
}

impl Audio for ArrangerTui {
    #[inline] fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        if self.process(client, scope) == Control::Quit {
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
