use crate::*;

impl Arrangement {
    fn device_add_lv2 (&mut self) -> Usually<()> {
        todo!();
        Ok(())
    }
    fn device_add_sampler (&mut self) -> Usually<()> {
        let name = self.jack.with_client(|c|c.name().to_string());
        let midi = self.track().expect("no active track").sequencer.midi_outs[0].name();
        let sampler = if let Ok(sampler) = Sampler::new(
            &self.jack,
            &format!("{}/Sampler", &self.track().expect("no active track").name),
            &[PortConnect::exact(format!("{name}:{midi}"))],
            &[&[], &[]],
            &[&[], &[]]
        ) {
            self.dialog = None;
            Device::Sampler(sampler)
        } else {
            self.dialog = Some(Dialog::Message(Message::FailedToAddDevice));
            return Err("failed to add device".into())
        };
        self.track_mut().expect("no active track").devices.push(sampler);
        Ok(())
    }
}
