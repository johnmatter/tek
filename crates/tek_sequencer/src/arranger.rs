//! Clip launcher and arrangement editor.

use crate::*;
use tek_core::Direction;

/// Represents the tracks and scenes of the composition.
pub struct Arranger {
    /// Name of arranger
    pub name:            String,
    /// Collection of tracks.
    pub tracks:          Vec<Sequencer>,
    /// Collection of scenes.
    pub scenes:          Vec<Scene>,
    /// Currently selected element.
    pub selected:        ArrangerFocus,
    /// Display mode of arranger
    pub mode:            ArrangerViewMode,

    pub focused:         bool,
    pub entered:         bool,
    pub focus_sequencer: bool,
    pub modal:           Option<Box<dyn ExitableComponent>>,
}

impl Arranger {
    pub fn new (name: &str) -> Self {
        Self {
            name:            name.into(),
            mode:            ArrangerViewMode::VerticalCompact2,
            selected:        ArrangerFocus::Clip(0, 0),
            scenes:          vec![],
            tracks:          vec![],
            entered:         true,
            focused:         true,
            focus_sequencer: false,
            modal:           None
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
    pub fn rename_selected (&mut self) {
        self.modal = Some(Box::new(ArrangerRenameModal::new(
            self.selected,
            match self.selected {
                ArrangerFocus::Mix => self.name.clone(),
                ArrangerFocus::Track(t) => self.tracks[t].name.clone(),
                ArrangerFocus::Scene(s) => self.scenes[s].name.clone(),
                ArrangerFocus::Clip(t, s) => self.tracks[t].phrases[s].read().unwrap().name.clone(),
            }
        )));
    }
}
