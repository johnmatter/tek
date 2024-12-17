use tek::{core::*, layout::*, tui::*, *};
use std::sync::{Arc, RwLock};

fn main () -> Usually<()> {
    Tui::run(Arc::new(RwLock::new(BspDemo(Default::default()))))?;
    Ok(())
}

pub struct BspDemo<E: Engine>(std::marker::PhantomData<E>);

render!(<Tui>|self:BspDemo<Tui>|Fill::wh(Align::c(
    Bsp::n(Bsp::s(Bsp::e(Bsp::w("00", "11"), "22"), "33"), "44")
)));

impl Handle<Tui> for BspDemo<Tui> {
    fn handle (&mut self, from: &TuiInput) -> Perhaps<bool> {
        Ok(None)
    }
}
