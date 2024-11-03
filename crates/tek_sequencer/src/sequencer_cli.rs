//! Phrase editor.
include!("lib.rs");
use tek_core::clap::{self, Parser};
pub fn main () -> Usually<()> { SequencerCli::parse().run() }

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct SequencerCli {
    /// Name of JACK client
    #[arg(short, long)]                         name:      Option<String>,
    /// Pulses per quarter note (sequencer resolution; default: 96)
    #[arg(short, long)]                         ppq:       Option<usize>,
    /// Default phrase duration (in pulses; default: 4 * PPQ = 1 bar)
    #[arg(short, long)]                         length:    Option<usize>,
    /// Whether to include a transport toolbar (default: true)
    #[arg(short, long, default_value_t = true)] transport: bool
}

impl SequencerCli {
    fn run (&self) -> Usually<()> {
        let name = self.name.map(|name|name.as_str()).unwrap_or("tek_arranger");
        Tui::run(JackClient::new(name)?.activate_with(|jack|{
            let mut transport = TransportToolbar::new(jack, None);
            let sequencer = Sequencer {
                jack:         jack.clone(),
                focus_cursor: (1, 1),
                phrases:      Arc::new(RwLock::new(PhrasePool::new())),
                editor:       PhraseEditor::new(),
                clock:        transport.clock.clone(),
                player:       Some(PhrasePlayer::new(jack, &transport.clock)),
                transport:    self.transport.then_some(Arc::new(RwLock::new(transport))),
            };
            if let Some(_) = self.name.as_ref() {
                // TODO: sequencer.name = Arc::new(RwLock::new(name.clone()));
            }
            if let Some(_) = self.ppq {
                // TODO: sequencer.ppq = ppq;
            }
            if let Some(_) = self.length {
                // TODO: if let Some(phrase) = sequencer.phrase.as_mut() {
                    //phrase.write().unwrap().length = length;
                //}
            }
            sequencer
        }))?;
        Ok(())
    }
}
