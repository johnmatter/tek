use tek::*;
use tek_edn::*;
use std::sync::{Arc, RwLock};
use crossterm::event::{*, KeyCode::*};

const EDN: &'static [&'static str] = &[
    include_str!("edn01.edn"),
    include_str!("edn02.edn"),
    include_str!("edn03.edn"),
    include_str!("edn04.edn"),
];

fn main () -> Usually<()> {
    let state = Arc::new(RwLock::new(Example(0)));
    Tui::new().unwrap().run(&state)?;
    Ok(())
}

pub struct Example(usize);

impl EdnViewData<TuiOut> for &Example {
    fn get_content <'a> (&'a self, sym: EdnItem<&'a str>) -> RenderBox<'a, TuiOut> {
        Box::new(Thunk::new(move||match sym {
            EdnItem::Sym(":title") => Tui::bg(Color::Rgb(60,10,10), Push::y(1,
                Align::n(format!("Example {}/{}:", self.0 + 1, EDN.len())))).boxed(),
            EdnItem::Sym(":code") => Tui::bg(Color::Rgb(10,60,10), Push::y(2,
                Align::n(format!("{}", EDN[self.0])))).boxed(),
            EdnItem::Sym(":hello-world") => "Hello world!".boxed(),
            EdnItem::Sym(":hello") => "Hello".boxed(),
            EdnItem::Sym(":world") => "world".boxed(),
            _ => "".boxed()
        }))
    }
}

impl Content<TuiOut> for Example {
    fn content (&self) -> impl Render<TuiOut> {
        let title   = Tui::bg(Color::Rgb(60,10,10), Push::y(1, Align::n(format!("Example {}/{}:", self.0 + 1, EDN.len()))));
        let code    = Tui::bg(Color::Rgb(10,60,10), Push::y(2, Align::n(format!("{}", EDN[self.0]))));
        let content = Tui::bg(Color::Rgb(10,10,60), EdnView::from_source(self, EDN[self.0]));
        Bsp::s(title, Bsp::n(code, content))
    }
}

impl Handle<TuiIn> for Example {
    fn handle (&mut self, input: &TuiIn) -> Perhaps<bool> {
        match input.event() {
            kpat!(Right) => self.0 = (self.0 + 1) % EDN.len(),
            kpat!(Left) => self.0 = if self.0 > 0 { self.0 - 1 } else { EDN.len() - 1 },
            _ => return Ok(None)
        }
        Ok(Some(true))
    }
}
