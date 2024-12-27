include!("./lib.rs");
pub fn main () -> Usually<()> { GrooveboxCli::parse().run() }
#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct GrooveboxCli {
    /// Name of JACK client
    #[arg(short, long)]
    name:      Option<String>,

    /// Whether to include a transport toolbar (default: true)
    #[arg(short, long, default_value_t = true)]
    transport: bool,

    /// MIDI outs to connect to (multiple accepted)
    #[arg(short='i', long)]
    midi_from: Vec<String>,

    /// MIDI ins to connect to (multiple accepted)
    #[arg(short='o', long)]
    midi_to:   Vec<String>,

    /// Audio ins to connect to (multiple accepted)
    #[arg(short='I', long)]
    audio_from: Vec<String>,

    /// Audio outs to connect to (multiple accepted)
    #[arg(short='O', long)]
    audio_to:   Vec<String>,
}
impl GrooveboxCli {
    fn run (&self) -> Usually<()> {
        Tui::run(JackClient::new("tek_groovebox")?.activate_with(|jack|{
            let mut app  = tek::tui::GrooveboxTui::try_from(jack)?;
            let jack     = jack.read().unwrap();
            let midi_in  = jack.register_port("i", MidiIn::default())?;
            let midi_out = jack.register_port("o", MidiOut::default())?;
            app.sequencer.player.midi_ins.push(midi_in);
            app.sequencer.player.midi_outs.push(midi_out);
            Ok(app)
        })?)?;
        Ok(())
    }
}

#[test] fn verify_groovebox_cli () {
    use clap::CommandFactory;
    GrooveboxCli::command().debug_assert();
}
