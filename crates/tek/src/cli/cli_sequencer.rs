include!("../lib.rs");

pub fn main () -> Usually<()> {
    SequencerCli::parse().run()
}

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct SequencerCli {
    /// Name of JACK client
    #[arg(short, long)]
    name:      Option<String>,
    /// MIDI outs to connect to (multiple instances accepted)
    #[arg(short='i', long)]
    midi_from: Vec<String>,
    /// MIDI ins to connect to (multiple instances accepted)
    #[arg(short='o', long)]
    midi_to:   Vec<String>,
    /// Default phrase duration (in pulses; default: 4 * PPQ = 1 bar)
    #[arg(short, long)]
    length:    Option<usize>,
    /// Whether to include a transport toolbar (default: true)
    #[arg(short, long, default_value_t = true)]
    transport: bool
}

impl SequencerCli {
    fn run (&self) -> Usually<()> {
        let name = self.name.as_ref().map(|n|n.as_str()).unwrap_or("tek_sequencer");
        Tui::run(JackClient::new(name)?.activate_with(|jack|{
            let mut app  = SequencerTui::try_from(jack)?;
            let jack     = jack.read().unwrap();
            let midi_in  = jack.register_port("in", MidiIn::default())?;
            let midi_out = jack.register_port("out", MidiOut::default())?;
            for port in self.midi_from.iter() {
                if let Some(port) = jack.port_by_name(&port) {
                    jack.client().connect_ports(&port, &midi_in)?;
                } else {
                    panic!("Missing MIDI output: {port}");
                }
            }
            for port in self.midi_to.iter() {
                if let Some(port) = jack.port_by_name(&port) {
                    jack.client().connect_ports(&midi_out, &port)?;
                } else {
                    panic!("Missing MIDI output: {port}");
                }
            }
            app.player.midi_ins.push(midi_in);
            app.player.midi_outs.push(midi_out);
            if let Some(_) = self.name.as_ref() {
                // TODO: sequencer.name = Arc::new(RwLock::new(name.clone()));
            }
            if let Some(_) = self.length {
                // TODO: if let Some(phrase) = sequencer.phrase.as_mut() {
                    //phrase.write().unwrap().length = length;
                //}
            }
            Ok(app)
        })?)?;
        Ok(())
    }
}

#[test] fn verify_sequencer_cli () {
    use clap::CommandFactory;
    SequencerCli::command().debug_assert();
}
