include!("lib.rs");

use tek_core::clap::{self, Parser};

pub fn main () -> Usually<()> {
    Tui::run(Arc::new(RwLock::new(crate::ArrangerStandalone::from_args()?)))?;
    Ok(())
}

struct ArrangerStandalone {
    /// Contains all the sequencers.
    arranger:        Arranger,
    /// Controls the JACK transport.
    transport:       Option<TransportToolbar>,
    /// This allows the sequencer view to be moved or hidden.
    show_sequencer:  Option<tek_core::Direction>,
    /// 
    focus:           usize,
}

focus!(ArrangerStandalone (focus) : 2 => [ transport, arranger ]);

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct ArrangerCli {
    /// Name of JACK client
    #[arg(short, long)]
    name: Option<String>,
    /// Pulses per quarter note (arruencer resolution; default: 96)
    #[arg(short, long)]
    ppq: Option<usize>,
    /// Whether to include a transport toolbar (default: true)
    #[arg(short, long)]
    transport: Option<bool>,
    /// Number of tracks
    #[arg(short = 'x', long, default_value_t = 8)]
    tracks: usize,
    /// Number of scenes
    #[arg(short, long, default_value_t = 8)]
    scenes: usize,
}

impl ArrangerStandalone {
    pub fn from_args () -> Usually<Self> {
        let args = ArrangerCli::parse();
        let mut arranger = Arranger::new("");
        let mut transport = match args.transport {
            Some(true) => Some(TransportToolbar::new(None)),
            _ => None
        };
        if let Some(name) = args.name {
            *arranger.name.write().unwrap() = name.clone();
        }
        for _ in 0..args.tracks {
            let track = arranger.track_add(None)?;
            for _ in 0..args.scenes {
                track.phrases.push(
                    Arc::new(RwLock::new(Phrase::new("", 96 * 4, None)))
                );
            }
        }
        for _ in 0..args.scenes {
            let _scene = arranger.scene_add(None)?;
            //for i in 0..args.tracks {
                //scene.clips[i] = Some(i);
            //}
        }
        transport.set_focused(true);
        Ok(ArrangerStandalone {
            transport,
            show_sequencer: Some(tek_core::Direction::Down),
            arranger,
            focus: 0
        })
    }
}

impl Render<Tui> for ArrangerStandalone {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        let area = to.area();
        let sequencer = self.arranger.sequencer();
        let result = Split::down()
            .add_ref(&self.transport)
            .add_ref(&self.arranger)
            .add_ref(&sequencer)
            //.focus(Some(self.focus))
            .render(to)?;
        if let Some(ref modal) = self.arranger.modal {
            to.fill_bg(area, Nord::bg_lo(false, false));
            to.fill_fg(area, Nord::bg_hi(false, false));
            modal.render(to)?;
        }
        Ok(result)
    }
}

impl Handle<Tui> for ArrangerStandalone {
    fn handle (&mut self, e: &AppEvent) -> Usually<bool> {
        match e {
            AppEvent::Input(Event::Key(KeyEvent { code: KeyCode::Char(' '), .. })) => {
                if let Some(ref mut transport) = self.transport {
                    transport.toggle_play()?;
                    Ok(true)
                } else {
                    Ok(false)
                }
            },
            AppEvent::Input(Event::Key(KeyEvent { code: KeyCode::Tab, .. })) => {
                self.focus_next();
                Ok(true)
            },
            AppEvent::Input(Event::Key(KeyEvent { code: KeyCode::BackTab, .. })) => {
                self.focus_prev();
                Ok(true)
            },
            AppEvent::Input(Event::Key(KeyEvent { code: KeyCode::Down, .. })) => {
                if self.focus == 0 || (
                    self.focus == 1 && self.arranger.is_last_row()
                ) {
                    self.focus_next();
                    Ok(true)
                } else {
                    self.focused_mut().handle(e)
                }
            },
            AppEvent::Input(Event::Key(KeyEvent { code: KeyCode::Up, .. })) => {
                if self.focus == 1 && self.arranger.is_first_row() {
                    self.focus_prev();
                    Ok(true)
                } else {
                    self.focused_mut().handle(e)
                }
            },
            _ => self.focused_mut().handle(e)
        }
    }
}

struct SequencerProxy(Arc<RwLock<Arranger>>);

impl Handle for SequencerProxy {
    fn handle (&mut self, e: &AppEvent) -> Usually<bool> {
        match self.0.write().unwrap().sequencer_mut() {
            Some(sequencer) => sequencer.handle(e),
            None => Ok(false)
        }
    }
}
