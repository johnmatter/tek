#![allow(unused)]
#![allow(clippy::unit_arg)]
include!("../lib.rs");
pub fn main () -> Usually<()> {
    GrooveboxCli::parse().run()
}

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct GrooveboxCli;

impl GrooveboxCli {
    fn run (&self) -> Usually<()> {
        Tui::run(JackClient::new("tek_groovebox")?.activate_with(|jack|{
            let app = GrooveboxTui::try_from(jack)?;
            let midi_out    = jack.read().unwrap().register_port("out",  MidiOut::default())?;
            let midi_in_1   = jack.read().unwrap().register_port("in1",  MidiIn::default())?;
            let midi_in_2   = jack.read().unwrap().register_port("in2",  MidiIn::default())?;
            let audio_in_1  = jack.read().unwrap().register_port("inL",  AudioIn::default())?;
            let audio_in_2  = jack.read().unwrap().register_port("inR",  AudioIn::default())?;
            let audio_out_1 = jack.read().unwrap().register_port("out1", AudioOut::default())?;
            let audio_out_2 = jack.read().unwrap().register_port("out2", AudioOut::default())?;
            Ok(app)
        })?)?;
        Ok(())
    }
}
