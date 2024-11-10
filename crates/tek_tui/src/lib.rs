pub(crate) use tek_api::*;
pub(crate) use tek_core::crossterm::event::{KeyCode, KeyModifiers};
pub(crate) use tek_core::midly::{num::u7, live::LiveEvent, MidiMessage};
pub(crate) use tek_core::jack::*;

pub(crate) use std::collections::BTreeMap;
pub(crate) use std::sync::{Arc, Mutex, RwLock};
pub(crate) use std::path::PathBuf;
pub(crate) use std::ffi::OsString;
pub(crate) use std::fs::read_dir;

submod! {
    tui_app
    tui_app_foc

    tui_arrangement
    tui_arrangement_cmd
    tui_arrangement_foc

    tui_arranger
    tui_arranger_bar
    tui_arranger_cmd
    tui_arranger_foc
    tui_arranger_hor
    tui_arranger_ver

    //tui_mixer      // TODO
    //tui_mixer_cmd

    tui_phrase
    tui_phrase_cmd

    //tui_plugin     // TODO
    //tui_plugin_cmd
    //tui_plugin_lv2
    //tui_plugin_lv2_gui
    //tui_plugin_vst2
    //tui_plugin_vst3

    tui_pool
    tui_pool_cmd
    tui_pool_length
    tui_pool_rename

    //tui_sampler    // TODO
    //tui_sampler_cmd

    tui_sequencer
    tui_sequencer_bar
    tui_sequencer_cmd
    tui_sequencer_foc

    tui_theme

    tui_transport
    tui_transport_bar
    tui_transport_cmd
    tui_transport_foc
}
