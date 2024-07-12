pub mod chain;
pub mod arranger;
pub mod sequencer;
pub mod transport;
pub mod plugin;
pub mod border;
pub mod theme;
pub mod split;

pub use self::split::*;
pub use self::border::*;
pub use self::theme::*;
pub use self::arranger::*;
pub use self::chain::ChainView;
pub use self::sequencer::{SequencerView, BufferedSequencerView};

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
