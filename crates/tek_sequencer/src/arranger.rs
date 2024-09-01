//! Clip launcher and arrangement editor.
use crate::*;

/// Represents the tracks and scenes of the composition.
pub struct Arranger {
    /// Name of arranger
    pub name:     Arc<RwLock<String>>,
    /// Collection of tracks.
    pub tracks:   Vec<Sequencer>,
    /// Collection of scenes.
    pub scenes:   Vec<Scene>,
    /// Currently selected element.
    pub selected: ArrangerFocus,
    /// Display mode of arranger
    pub mode:     ArrangerViewMode,
    /// Slot for modal dialog displayed on top of app.
    pub modal:    Option<Box<dyn ExitableComponent>>,
    /// Whether the arranger is currently focused
    pub focused:  bool
}

focusable!(Arranger (focused));

impl Arranger {
    pub fn new (name: &str) -> Self {
        Self {
            name:     Arc::new(RwLock::new(name.into())),
            mode:     ArrangerViewMode::VerticalCompact2,
            selected: ArrangerFocus::Clip(0, 0),
            scenes:   vec![],
            tracks:   vec![],
            modal:    None,
            focused:  false
        }
    }
    pub fn activate (&mut self) {
        match self.selected {
            ArrangerFocus::Scene(s) => {
                for (track_index, track) in self.tracks.iter_mut().enumerate() {
                    track.sequence = self.scenes[s].clips[track_index];
                    track.reset = true;
                }
            },
            ArrangerFocus::Clip(t, s) => {
                self.tracks[t].sequence = self.scenes[s].clips[t];
                self.tracks[t].reset = true;
            },
            _ => {}
        }
    }
    pub fn sequencer (&self) -> Option<&Sequencer> {
        self.selected.track()
            .map(|track|self.tracks.get(track))
            .flatten()
    }
    pub fn sequencer_mut (&mut self) -> Option<&mut Sequencer> {
        self.selected.track()
            .map(|track|self.tracks.get_mut(track))
            .flatten()
    }
    pub fn show_phrase (&mut self) -> Usually<()> {
        //unimplemented!()
        //let phrase = self.phrase();
        //self.sequencer.show(phrase)
        Ok(())
    }
    pub fn is_first_row (&self) -> bool {
        let selected = self.selected;
        selected.is_mix() || selected.is_track() || match selected {
            ArrangerFocus::Clip(_, s) =>
                s == 0,
            _ => false
        }
    }
    pub fn is_last_row (&self) -> bool {
        let selected = self.selected;
        match selected {
            ArrangerFocus::Scene(s) =>
                s == self.scenes.len() - 1,
            ArrangerFocus::Clip(_, s) =>
                s == self.scenes.len() - 1,
            _ => false
        }
    }
}
