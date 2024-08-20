/// Phrase editor.

pub(crate) use tek_core::*;
pub(crate) use tek_core::ratatui::prelude::*;
pub(crate) use tek_core::crossterm::event::{KeyCode, KeyModifiers};
pub(crate) use tek_core::midly::{num::u7, live::LiveEvent, MidiMessage};
pub(crate) use tek_core::jack::*;
pub(crate) use std::sync::{Arc, RwLock};

submod! {
    arranger
    arranger_cli
    arranger_focus
    arranger_handle
    arranger_track
    arranger_view
    arranger_modal
    midi
    phrase
    scene
    sequencer
    sequencer_cli
    sequencer_handle
    sequencer_render
    transport
    transport_focus
    transport_handle
    transport_render
}

pubmod! {
    arranger_view_h
    arranger_view_v
}
