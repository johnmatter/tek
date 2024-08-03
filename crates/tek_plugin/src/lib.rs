//! Plugin (currently LV2 only; TODO other formats)

pub(crate) use tek_core::*;
pub(crate) use tek_core::ratatui::prelude::*;
pub(crate) use tek_core::crossterm::event::{KeyCode, KeyModifiers};
pub(crate) use tek_jack::*;
pub(crate) use tek_jack::jack::*;

use std::sync::Arc;
use std::sync::Mutex;

submod! {
    plugin
    lv2
    lv2_gui
    vst2
    vst3
}
