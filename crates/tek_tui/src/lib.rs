pub(crate) use tek_core::crossterm::event::{KeyCode, KeyModifiers};
pub(crate) use tek_core::midly::{num::u7, live::LiveEvent, MidiMessage};
pub(crate) use tek_core::jack::*;
pub(crate) use tek_api::*;
pub(crate) use tek_snd::*;

pub(crate) use std::collections::BTreeMap;
pub(crate) use std::sync::{Arc, Mutex, RwLock};
pub(crate) use std::path::PathBuf;
pub(crate) use std::ffi::OsString;
pub(crate) use std::fs::read_dir;

submod! {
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

pub struct AppView<E, A, C>
where
    E: Engine,
    A: Widget<Engine = E> + Handle<E> + Audio,
    C: Command<A>,
{
    pub app:        A,
    pub cursor:     (usize, usize),
    pub entered:    bool,
    pub menu_bar:   Option<MenuBar<E, A, C>>,
    pub status_bar: Option<Box<dyn Widget<Engine = E>>>,
    pub history:    Vec<C>,
    pub size:       Measure<E>,
}

impl<E, A, C> AppView<E, A, C>
where
    E: Engine,
    A: Widget<Engine = E> + Handle<E> + Audio,
    C: Command<A>
{
    pub fn new (
        app:        A,
        menu_bar:   Option<MenuBar<E, A, C>>,
        status_bar: Option<Box<dyn Widget<Engine = E>>>,
    ) -> Self {
        Self {
            app,
            cursor:     (0, 0),
            entered:    false,
            history:    vec![],
            size:       Measure::new(),
            menu_bar,
            status_bar,
        }
    }
}

impl<A, C> Content for AppView<Tui, A, C>
where
    A: Widget<Engine = Tui> + Handle<Tui> + Audio,
    C: Command<A>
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
            Split::up(
                if self.status_bar.is_some() { 1 } else { 0 },
                widget(&self.status_bar),
                widget(&self.app)
            )
        )
    }
}

#[derive(Debug, Copy, Clone)]
pub enum AppViewCommand<T: std::fmt::Debug + Copy + Clone> {
    Focus(FocusCommand),
    Undo,
    Redo,
    App(T)
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum AppViewFocus<F: std::fmt::Debug + Copy + Clone + PartialEq> {
    Menu,
    Content(F),
}

impl<A, C> FocusGrid for AppView<Tui, A, C>
where
    A: Widget<Engine = Tui> + Handle<Tui> + Audio + FocusGrid,
    C: Command<A>
{
    type Item = AppViewFocus<<A as FocusGrid>::Item>;
    fn cursor (&self) -> (usize, usize) {
        self.cursor
    }
    fn cursor_mut (&mut self) -> &mut (usize, usize) {
        &mut self.cursor
    }
    fn focus_enter (&mut self) {
        let focused = self.focused();
        if !self.entered {
            self.entered = true;
            // TODO
        }
    }
    fn focus_exit (&mut self) {
        if self.entered {
            self.entered = false;
            // TODO
        }
    }
    fn entered (&self) -> Option<Self::Item> {
        if self.entered {
            Some(self.focused())
        } else {
            None
        }
    }
    fn layout (&self) -> &[&[Self::Item]] {
        &[
            &[AppViewFocus::Menu],
            FocusGrid::layout(&self.ui)
            //&[AppViewFocus::Content(())],
        ]
    }
    fn update_focus (&mut self) {
        // TODO
    }
}
