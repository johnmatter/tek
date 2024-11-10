use crate::*;

pub struct MixerAudio {
    model: Arc<RwLock<Mixer>>
}

impl From<&Arc<RwLock<Mixer>>> for MixerAudio {
    fn from (model: &Arc<RwLock<Mixer>>) -> Self {
        Self { model: model.clone() }
    }
}

impl Audio for MixerAudio {
    fn process (&mut self, _: &Client, _: &ProcessScope) -> Control {
        Control::Continue
    }
}
