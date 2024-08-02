//! Rendering of application to display.

use crate::{render, App, core::*, devices::chain::ChainView, model::MODAL};

submod! { border split theme }

render!(App |self, buf, area| {
    Split::down([
        &self.transport,
        &self.arranger,
        &If(self.arranger.selected.is_clip(), &Split::right([
            &ChainView::vertical(&self),
            &self.sequencer,
        ]))
    ]).render(buf, area)?;
    if let Some(ref modal) = *MODAL.lock().unwrap() {
        modal.render(buf, area)?;
    }
    Ok(area)
});

#[derive(Default)]
pub struct BigBuffer {
    pub width:   usize,
    pub height:  usize,
    pub content: Vec<Cell>
}

impl BigBuffer {
    pub fn new (width: usize, height: usize) -> Self {
        Self { width, height, content: vec![Cell::default(); width*height] }
    }
    pub fn get (&self, x: usize, y: usize) -> Option<&Cell> {
        let i = self.index_of(x, y);
        self.content.get(i)
    }
    pub fn get_mut (&mut self, x: usize, y: usize) -> Option<&mut Cell> {
        let i = self.index_of(x, y);
        self.content.get_mut(i)
    }
    pub fn index_of (&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }
}
