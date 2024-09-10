include!("lib.rs");

use tek_core::clap::{self, Parser};

pub fn main () -> Usually<()> {
    Tui::run(Arc::new(RwLock::new(crate::ArrangerStandalone::from_args()?)))?;
    Ok(())
}

struct ArrangerStandalone<E: Engine> {
    /// Contains all the sequencers.
    arranger:       Arranger<E>,
    /// Controls the JACK transport.
    transport:      Option<TransportToolbar<E>>,
    /// This allows the sequencer view to be moved or hidden.
    show_sequencer: Option<tek_core::Direction>,
    /// 
    focus:          usize,
}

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

impl ArrangerStandalone<Tui> {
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

impl Widget for ArrangerStandalone<Tui> {
    type Engine = Tui;
    fn layout (&self, to: [u16;4]) -> Perhaps<[u16;4]> {
        Ok(Some(to))
    }
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        let area = to.area();
        let sequencer = self.arranger.sequencer()
            .map(|t|t as &dyn Widget<Engine = Tui>);
        let result = Split::down(|add|{
            add(&self.transport)?;
            add(&self.arranger)?;
            add(&sequencer)?;
            Ok(())
        })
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

impl Handle<Tui> for ArrangerStandalone<Tui> {
    fn handle (&mut self, from: &Tui) -> Perhaps<bool> {
        match from.event() {
            key!(KeyCode::Char(' ')) => {
                if let Some(ref mut transport) = self.transport {
                    transport.toggle_play()?;
                    Ok(Some(true))
                } else {
                    Ok(None)
                }
            },
            key!(KeyCode::Tab) => {
                self.focus_next();
                Ok(Some(true))
            },
            key!(KeyCode::BackTab) => {
                self.focus_prev();
                Ok(Some(true))
            },
            key!(KeyCode::Down) => {
                if self.focus == 0 || (
                    self.focus == 1 && self.arranger.is_last_row()
                ) {
                    self.focus_next();
                    Ok(Some(true))
                } else {
                    self.focused_mut().handle(from)
                }
            },
            key!(KeyCode::Up) => {
                if self.focus == 1 && self.arranger.is_first_row() {
                    self.focus_prev();
                    Ok(Some(true))
                } else {
                    self.focused_mut().handle(from)
                }
            },
            _ => self.focused_mut().handle(from)
        }
    }
}

struct SequencerProxy<E: Engine>(Arc<RwLock<Arranger<E>>>);

impl Handle<Tui> for SequencerProxy<Tui> {
    fn handle (&mut self, from: &Tui) -> Perhaps<bool> {
        self.0.write().unwrap().handle(from)
    }
}

impl Focus<2, Tui> for ArrangerStandalone<Tui> {
    fn focus (&self) -> usize {
        self.focus
    }
    fn focus_mut (&mut self) -> &mut usize {
        &mut self.focus
    }
    fn focusable (&self) -> [&dyn Focusable<Tui>;2] {
        [
            &self.transport as &dyn Focusable<Tui>,
            &self.arranger  as &dyn Focusable<Tui>,
        ]
    }
    fn focusable_mut (&mut self) -> [&mut dyn Focusable<Tui>;2] {
        [
            &mut self.transport as &mut dyn Focusable<Tui>,
            &mut self.arranger  as &mut dyn Focusable<Tui>,
        ]
    }
}
