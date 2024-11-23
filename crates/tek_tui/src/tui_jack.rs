use crate::*;

impl Audio for TransportTui {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        ClockAudio(self).process(client, scope)
    }
}

impl Audio for SequencerTui {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        let t0 = self.perf.get_t0();
        if ClockAudio(self).process(client, scope) == Control::Quit {
            return Control::Quit
        }
        if PlayerAudio(
            &mut self.player,
            &mut self.note_buf,
            &mut self.midi_buf,
        ).process(client, scope) == Control::Quit {
            return Control::Quit
        }
        self.perf.update(t0, scope);
        Control::Continue
    }
}

impl Audio for ArrangerTui {
    #[inline] fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        if TracksAudio(
            &mut self.tracks,
            &mut self.note_buf,
            &mut self.midi_buf,
            Default::default(),
        ).process(client, scope) == Control::Quit {
            return Control::Quit
        }
        // FIXME: one of these per playing track
        if let ArrangerSelection::Clip(t, s) = self.selected {
            let phrase = self.scenes().get(s).map(|scene|scene.clips.get(t));
            if let Some(Some(Some(phrase))) = phrase {
                if let Some(track) = self.tracks().get(t) {
                    if let Some((ref started_at, Some(ref playing))) = track.player.play_phrase {
                        let phrase = phrase.read().unwrap();
                        if *playing.read().unwrap() == *phrase {
                            let pulse = self.current().pulse.get();
                            let start = started_at.pulse.get();
                            let now   = (pulse - start) % phrase.length as f64;
                            self.now().set(now);
                            return Control::Continue
                        }
                    }
                }
            }
        }
        self.now().set(0.);
        return Control::Continue
    }
}
