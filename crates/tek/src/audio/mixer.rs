use crate::*;

#[derive(Debug)]
pub struct Mixer {
    /// JACK client handle (needs to not be dropped for standalone mode to work).
    pub jack:            Arc<RwLock<JackClient>>,
    pub name:            String,
    pub tracks:          Vec<MixerTrack>,
    pub selected_track:  usize,
    pub selected_column: usize,
}

pub struct MixerAudio {
    model: Arc<RwLock<Mixer>>
}

impl From<&Arc<RwLock<Mixer>>> for MixerAudio {
    fn from (model: &Arc<RwLock<Mixer>>) -> Self {
        Self { model: model.clone() }
    }
}

audio!(|self: MixerAudio, _, _|Control::Continue);
