use crate::*;

#[derive(Debug)]
pub enum Device {
    #[cfg(feature = "sequencer")] Sequencer(MidiPlayer),
    #[cfg(feature = "sampler")]   Sampler(Sampler),
    #[cfg(feature = "lv2")]       Lv2(Lv2),  // TODO
    #[cfg(feature = "vst2")]      Vst2, // TODO
    #[cfg(feature = "vst3")]      Vst3, // TODO
    #[cfg(feature = "clap")]      Clap, // TODO
    #[cfg(feature = "sf2")]       Sf2,  // TODO
}

impl Device {
    pub fn name (&self) -> &str {
        match self {
            Self::Sampler(sampler) => sampler.name.as_ref(),
            _ => todo!(),
        }
    }
}

pub struct DeviceAudio<'a>(pub &'a mut Device);

audio!(|self: DeviceAudio<'a>, client, scope|{
    use Device::*;
    match self.0 {
        #[cfg(feature = "sequencer")] Sequencer(sequencer) =>
            { Control::Continue /* TODO */ },
        #[cfg(feature = "sampler")] Sampler(sampler) =>
            SamplerAudio(sampler).process(client, scope),
        #[cfg(feature = "lv2")] Lv2(lv2) =>
            { todo!() }, // TODO
        #[cfg(feature = "vst2")] Vst2 =>
            { todo!() }, // TODO
        #[cfg(feature = "vst3")] Vst3 =>
            { todo!() }, // TODO
        #[cfg(feature = "clap")] Clap =>
            { todo!() }, // TODO
        #[cfg(feature = "sf2")] Sf2 =>
            { todo!() }, // TODO
    }
});
