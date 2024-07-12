//! Rendering of application to display.

pub mod arranger;
pub mod border;
pub mod chain;
pub mod help;
pub mod plugin;
pub mod sequencer;
pub mod split;
pub mod theme;
pub mod transport;

pub use self::arranger::*;
pub use self::border::*;
pub use self::chain::ChainView;
pub use self::help::*;
pub use self::sequencer::{SequencerView, BufferedSequencerView};
pub use self::split::*;
pub use self::theme::*;

use crate::{render, App, core::*};

render!(App |self, buf, area| {
    Split::down([
        &self.transport,
        &ArrangerView::new(&self, !self.arranger_mode),
        &If(self.track_cursor > 0, &Split::right([
            &ChainView::vertical(&self),
            &SequencerView::new(&self),
        ]))
    ]).render(buf, area)?;
    if let Some(ref modal) = self.modal {
        modal.render(buf, area)?;
    }
    Ok(area)
});
