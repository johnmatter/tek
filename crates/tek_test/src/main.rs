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
            add(&FillBg(Color::Rgb(0,128,128)))?;
            add(&Split::down(|add|{
                add(&Layers::new(|add|{
                    //add(&Outset::WH(1, 1, FillBg(Color::Rgb(0,128,0))))?;
                    add(&Align::Center("55555"))?;
                    add(&Align::Center("FOO"))?;
                    add(&FillBg(Color::Rgb(0,128,0)))?;
                    //add(&FillBg(Color::Rgb(0,128,0)))?;
                    Ok(())
                }))?;
                add(&Layers::new(|add|{
                    add(&Align::Center("7777777"))?;
                    add(&Align::Center("BAR"))?;
                    add(&FillBg(Color::Rgb(0,0,128)))?;
                    //add(&Outset::WH(1, 1, FillBg(Color::Rgb(0,0,128))))?;
                    //add(&FillBg(Color::Rgb(0,0,128)))?;
                    //add(&FillBg(Color::Rgb(0,0,128)))?;
                    Ok(())
                }))
            }))
            //add(&Outset::WH(1, 1, FillBg(Color::Rgb(0,128,128))))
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

#[cfg(test)]
mod test {
    use tek_core::*;
    #[test]
    fn test_stuff () -> Usually<()>  {
        let area: [u16;4] = [0, 0, 100, 100];
        assert_eq!("1".layout(area)?,
            Some([0, 0, 1, 1]));
        assert_eq!("333".layout(area)?,
            Some([0, 0, 3, 1]));
        assert_eq!(Layers::new(|add|{add(&"1")?;add(&"333")}).layout(area)?,
            Some([0, 0, 3, 1]));
        assert_eq!(Split::down(|add|{add(&"1")?;add(&"333")}).layout(area)?,
            Some([0, 0, 3, 2]));
        assert_eq!(Split::right(|add|{add(&"1")?;add(&"333")}).layout(area)?,
            Some([0, 0, 4, 1]));
        assert_eq!(Split::down(|add|{
            add(&Split::right(|add|{add(&"1")?;add(&"333")}))?;
            add(&"55555")
        }).layout(area)?,
            Some([0, 0, 5, 2]));
        let area: [u16;4] = [1, 1, 100, 100];
        assert_eq!(Outset::W(1, Split::right(|add|{add(&"1")?;add(&"333")})).layout(area)?,
            Some([0, 1, 6, 1]));
        assert_eq!(Outset::H(1, Split::right(|add|{add(&"1")?;add(&"333")})).layout(area)?,
            Some([1, 0, 4, 3]));
        assert_eq!(Outset::WH(1, 1, Split::right(|add|{add(&"1")?;add(&"333")})).layout(area)?,
            Some([0, 0, 6, 3]));
        assert_eq!(Split::down(|add|{
            add(&Outset::WH(1, 1, "1"))?;
            add(&Outset::WH(1, 1, "333"))
        }).layout(area)?,
            Some([1, 1, 5, 6]));
        let area: [u16;4] = [1, 1, 95, 100];
        assert_eq!(Align::Center(Split::down(|add|{
            add(&Outset::WH(1, 1, "1"))?;
            add(&Outset::WH(1, 1, "333"))
        })).layout(area)?,
            Some([46, 48, 5, 6]));
        assert_eq!(Align::Center(Split::down(|add|{
            add(&Layers::new(|add|{
                //add(&Outset::WH(1, 1, FillBg(Color::Rgb(0,128,0))))?;
                add(&Outset::WH(1, 1, "1"))?;
                add(&Outset::WH(1, 1, "333"))?;
                //add(&FillBg(Color::Rgb(0,128,0)))?;
                Ok(())
            }))?;
            add(&Layers::new(|add|{
                //add(&Outset::WH(1, 1, FillBg(Color::Rgb(0,0,128))))?;
                add(&Outset::WH(1, 1, "555"))?;
                add(&Outset::WH(1, 1, "777777"))?;
                //add(&FillBg(Color::Rgb(0,0,128)))?;
                Ok(())
            }))
        })).layout(area)?,
            Some([46, 48, 5, 6]));
        Ok(())
    }
}
