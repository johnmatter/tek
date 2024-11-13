use crate::*;

impl Audio for TransportModel {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        TransportRefAudio(self).process(client, scope)
    }
}

pub struct TransportRefAudio<'a, T: TransportModelApi + Send + Sync>(pub(crate) &'a mut T);

impl<'a, T: TransportModelApi + Send + Sync> Audio for TransportRefAudio<'a, T> {
    #[inline] fn process (&mut self, _: &Client, scope: &ProcessScope) -> Control {
        let state = &mut self.0;
        let times = scope.cycle_times().unwrap();
        let CycleTimes { current_frames, current_usecs, next_usecs: _, period_usecs: _ } = times;
        let _chunk_size = scope.n_frames() as usize;
        let transport = state.transport().query().unwrap();
        state.clock().current.sample.set(transport.pos.frame() as f64);
        let mut playing = state.clock().playing.write().unwrap();
        let mut started = state.clock().started.write().unwrap();
        if *playing != Some(transport.state) {
            match transport.state {
                TransportState::Rolling => {
                    *started = Some((current_frames as usize, current_usecs as usize))
                },
                TransportState::Stopped => {
                    *started = None
                },
                _ => {}
            }
        };
        *playing = Some(transport.state);
        if *playing == Some(TransportState::Stopped) {
            *started = None;
        }
        state.clock().current.update_from_usec(match *started {
            Some((_, usecs)) => current_usecs as f64 - usecs as f64,
            None => 0.
        });
        Control::Continue
    }
}
