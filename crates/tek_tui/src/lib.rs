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
    tui_command
    tui_control
    tui_focus
    tui_handle
    tui_init
    tui_input
    tui_jack
    tui_menu
    tui_model
    tui_select
    tui_status
    tui_theme
    tui_view
}

fn content_with_menu_and_status <'a, S: Send + Sync + 'a, C: Command<S>> (
    content:    &'a impl Widget<Engine = Tui>,
    menu_bar:   Option<&'a MenuBar<Tui, S, C>>,
    status_bar: Option<impl Widget<Engine = Tui>>
) -> impl Widget<Engine = Tui> + 'a {
    let menus = menu_bar.as_ref().map_or_else(
        ||&[] as &[Menu<_, _, _>],
        |m|m.menus.as_slice()
    );
    let content = Either(
        status_bar.is_none(),
        widget(&content),
        Split::up(
            1,
            widget(status_bar.as_ref().unwrap()),
            widget(&content)
        ),
    );
    Either(
        menu_bar.is_none(),
        widget(&content),
        Split::down(
            1,
            row!(menu in menus.iter() => {
                row!(" ", menu.title.as_str(), " ")
            }),
            widget(&content)
        )
    )
}
