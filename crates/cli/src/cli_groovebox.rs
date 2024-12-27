include!("./lib.rs");
pub fn main () -> Usually<()> { GrooveboxCli::parse().run() }
#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct GrooveboxCli;
impl GrooveboxCli {
    fn run (&self) -> Usually<()> {
        Tui::run(JackClient::new("tek_groovebox")?.activate_with(|jack|{
            let app = tek::tui::GrooveboxTui::try_from(jack)?;
            let jack = jack.read().unwrap();
            let _midi_out    = jack.register_port("out",  MidiOut::default())?;
            let _midi_in_1   = jack.register_port("in1",  MidiIn::default())?;
            let _midi_in_2   = jack.register_port("in2",  MidiIn::default())?;
            let _audio_in_1  = jack.register_port("inL",  AudioIn::default())?;
            let _audio_in_2  = jack.register_port("inR",  AudioIn::default())?;
            let _audio_out_1 = jack.register_port("out1", AudioOut::default())?;
            let _audio_out_2 = jack.register_port("out2", AudioOut::default())?;
            Ok(app)
        })?)?;
        Ok(())
    }
}
