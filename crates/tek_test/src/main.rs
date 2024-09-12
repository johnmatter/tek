use tek_core::*;
use tek_core::jack::*;

pub fn main () -> Usually<()> {
    Tui::run(Arc::new(RwLock::new(Demo::new())))?;
    Ok(())
}

pub struct Demo<E: Engine> {
    index: usize,
    items: Vec<Box<dyn Widget<Engine = E>>>
}

impl Demo<Tui> {
    fn new () -> Self {
        Self {
            index: 0,
            items: vec![
                Box::new(tek_sequencer::TransportPlayPauseButton {
                    _engine:   Default::default(),
                    transport: None,
                    value:     Some(TransportState::Stopped),
                    focused:   true
                }),
                Box::new(tek_sequencer::TransportPlayPauseButton {
                    _engine:   Default::default(),
                    transport: None,
                    value:     Some(TransportState::Rolling),
                    focused:   false
                }),
            ]
        }
    }
}

impl Content for Demo<Tui> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        //Align::Center("FOO")
        //Layers2::new(|_|Ok(()))
        //Layers2::new(|add|add(&Align::Center("FOO")))
        //Align::Center(&self.items[self.index] as &dyn Widget<Engine = Tui>)
        Align::Center(Layers::new(|add|{
            add(&Outset::WH(1, 1, FillBg(Color::Rgb(0,128,128))))?;
            add(&Split::down(|add|{
                add(&Layers::new(|add|{
                    add(&Outset::WH(1, 1, FillBg(Color::Rgb(0,128,0))))?;
                    add(&Align::Center("55555"))?;
                    add(&Align::Center("FOO"))?;
                    //add(&FillBg(Color::Rgb(0,128,0)))?;
                    Ok(())
                }))?;
                add(&Layers::new(|add|{
                    add(&Outset::WH(1, 1, FillBg(Color::Rgb(0,0,128))))?;
                    add(&Align::Center("7777777"))?;
                    add(&Align::Center("BAR"))?;
                    //add(&FillBg(Color::Rgb(0,0,128)))?;
                    Ok(())
                }))
            }))
        }))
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
