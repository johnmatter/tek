/// Phrase editor.

pub(crate) use tek_core::*;
pub(crate) use tek_core::ratatui::prelude::*;
pub(crate) use tek_core::crossterm::event::{KeyCode, KeyModifiers};
pub(crate) use tek_core::midly::{num::u7, live::LiveEvent, MidiMessage};
pub(crate) use tek_jack::jack::*;
pub(crate) use tek_timer::*;
pub(crate) use std::sync::{Arc, RwLock};

submod! {
    midi
    phrase
    sequencer
    sequencer_cli
    sequencer_handle
    sequencer_render
    sequencer_track
    arranger
    arranger_cli
    arranger_focus
    arranger_handle
    arranger_track
    arranger_view
    scene
}

pubmod! {
    arranger_view_h
    arranger_view_v
}
