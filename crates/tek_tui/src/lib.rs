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

    tui_apis
    tui_cmd
    tui_focus
    tui_handle
    tui_jack
    tui_menu
    tui_model
    tui_status
    tui_theme
    tui_select

    tui_phrase
    tui_sequencer

    //tui_mixer      // TODO
    //tui_plugin     // TODO
    //tui_plugin_lv2
    //tui_plugin_lv2_gui
    //tui_plugin_vst2
    //tui_plugin_vst3
    //tui_sampler    // TODO
    //tui_sampler_cmd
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
