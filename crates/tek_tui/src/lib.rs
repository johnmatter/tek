pub(crate) use tek_core::crossterm::event::{KeyCode, KeyModifiers};
pub(crate) use tek_core::midly::{num::u7, live::LiveEvent, MidiMessage};
pub(crate) use tek_core::jack::*;
pub(crate) use tek_api::*;

pub(crate) use std::collections::BTreeMap;
pub(crate) use std::sync::{Arc, Mutex, RwLock};
pub(crate) use std::path::PathBuf;
pub(crate) use std::ffi::OsString;
pub(crate) use std::fs::read_dir;

use std::fmt::Debug;

submod! {
    tui_arranger
    tui_arranger_cmd
    tui_arranger_focus
    tui_arranger_jack
    tui_arranger_scene
    tui_arranger_select
    tui_arranger_status
    tui_arranger_track
    tui_arranger_view

    //tui_mixer      // TODO
    tui_phrase
    tui_phrase_cmd
    tui_phrase_view
    //tui_plugin     // TODO
    //tui_plugin_lv2
    //tui_plugin_lv2_gui
    //tui_plugin_vst2
    //tui_plugin_vst3
    tui_pool
    tui_pool_cmd
    tui_pool_view
    //tui_sampler    // TODO
    //tui_sampler_cmd
    tui_sequencer
    tui_sequencer_cmd
    tui_sequencer_jack
    tui_sequencer_view
    tui_sequencer_focus
    tui_sequencer_status

    tui_status
    tui_theme
    tui_transport
    tui_transport_cmd
    tui_transport_focus
    tui_transport_jack
    tui_transport_view
}

// TODO
impl<A, C, S> Content for AppView<Tui, A, C, S>
where
    A: Widget<Engine = Tui> + Audio,
    C: Command<Self>,
    S: StatusBar,
{
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        let menus = self.menu_bar.as_ref().map_or_else(
            ||&[] as &[Menu<_, _, _>],
            |m|m.menus.as_slice()
        );
        Split::down(
            if self.menu_bar.is_some() { 1 } else { 0 },
            row!(menu in menus.iter() => {
                row!(" ", menu.title.as_str(), " ")
            }),
            Either(
                self.status_bar.is_some(),
                Split::up(
                    1,
                    widget(self.status_bar.as_ref().unwrap()),
                    widget(&self.app)
                ),
                widget(&self.app)
            )
        )
    }
}
