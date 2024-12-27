use crate::*;

pub enum MixerTrackCommand {}

/// A mixer track.
#[derive(Debug)]
pub struct MixerTrack {
    pub name:    String,
    /// Inputs of 1st device
    pub audio_ins: Vec<Port<AudioIn>>,
    /// Outputs of last device
    pub audio_outs: Vec<Port<AudioOut>>,
    /// Device chain
    pub devices: Vec<Box<dyn MixerTrackDevice>>,
}

//impl MixerTrackDevice for LV2Plugin {}

pub trait MixerTrackDevice: Debug + Send + Sync {
    fn boxed (self) -> Box<dyn MixerTrackDevice> where Self: Sized + 'static {
        Box::new(self)
    }
}

impl MixerTrackDevice for Sampler {}

impl MixerTrackDevice for Plugin {}
