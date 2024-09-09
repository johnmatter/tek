use tek_core::*;
use tek_core::jack::*;

pub fn main () -> Usually<()> {
    Tui::run(Arc::new(RwLock::new(Demo::new())))?;
    Ok(())
}

pub struct Demo<E: Engine> {
    index: usize,
    items: Vec<Box<dyn Component<E>>>
}

impl Demo<Tui> {
    fn new () -> Self {
        let mut items: Vec<Box<dyn Component<Tui>>> = vec![];
        items.push(Box::new(tek_sequencer::TransportPlayPauseButton {
            value:   Some(TransportState::Stopped),
            focused: true
        }));
        items.push(Box::new(tek_sequencer::TransportPlayPauseButton {
            value:   Some(TransportState::Rolling),
            focused: false
        }));
        Self { index: 0, items }
    }
}

impl<E: Engine> Content for Demo<E> {
    type Engine = E;
    fn content (&self) -> impl Widget<Engine = E> {
        Align::Center(Layers(&[
            &Outset::WH(2, 1, FillBg(Color::Rgb(0,128,128))),
            &Layers(&[
                &"---------",
                &Align::Center("...")
            ])
        ]))
    }
}

impl Handle<Tui> for Demo<Tui> {
    fn handle (&mut self, from: &Tui) -> Perhaps<bool> {
        match from.event() {
            key!(KeyCode::PageUp) => {
                self.index = (self.index + 1) % self.items.len();
                Ok(Some(true))
            },
            key!(KeyCode::PageDown) => {
                self.index = if self.index > 1 {
                    self.index - 1
                } else {
                    self.items.len() - 1
                };
                Ok(Some(true))
            },
            _ => Ok(None)
        }
    }
}
