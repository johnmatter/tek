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
