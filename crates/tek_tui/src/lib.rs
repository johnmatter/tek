pub(crate) use crossterm::event::{KeyCode, KeyModifiers};
pub(crate) use tek_core::midly::{num::u7, live::LiveEvent, MidiMessage};
pub(crate) use tek_core::{*, jack::*};
pub(crate) use tek_api::*;

pub(crate) use std::collections::BTreeMap;
pub(crate) use std::sync::{Arc, Mutex, RwLock};
pub(crate) use std::path::PathBuf;
pub(crate) use std::ffi::OsString;
pub(crate) use std::fs::read_dir;
pub(crate) use better_panic::{Settings, Verbosity};

submod! {
    tui_engine
    tui_engine_input
    tui_engine_output
    tui_engine_style

    tui_app_arranger
    tui_app_sequencer
    tui_app_transport

    tui_jack_transport
    tui_jack_sequencer
    tui_jack_arranger

    tui_control_arranger
    tui_control_file_browser
    tui_control_phrase_editor
    tui_control_phrase_length
    tui_control_phrase_list
    tui_control_phrase_rename
    tui_control_sequencer
    tui_control_transport

    tui_model_arranger
    tui_model_clock
    tui_model_file_browser
    tui_model_phrase_editor
    tui_model_phrase_length
    tui_model_phrase_list
    tui_model_phrase_player

    tui_view_arranger
    tui_view_file_browser
    tui_view_phrase_editor
    tui_view_phrase_length
    tui_view_phrase_list
    tui_view_phrase_selector
    tui_view_sequencer
    tui_view_transport
}

pub struct TuiTheme;

impl TuiTheme {
    pub fn border_bg () -> Color {
        Color::Rgb(40, 50, 30)
    }
    pub fn border_fg (focused: bool) -> Color {
        if focused { Color::Rgb(100, 110, 40) } else { Color::Rgb(70, 80, 50) }
    }
    pub fn title_fg (focused: bool) -> Color {
        if focused { Color::Rgb(150, 160, 90) } else { Color::Rgb(120, 130, 100) }
    }
    pub fn separator_fg (_: bool) -> Color {
        Color::Rgb(0, 0, 0)
    }
    pub const fn hotkey_fg () -> Color {
        Color::Rgb(255, 255, 0)
    }
    pub fn mode_bg () -> Color {
        Color::Rgb(150, 160, 90)
    }
    pub fn mode_fg () -> Color {
        Color::Rgb(255, 255, 255)
    }
    pub fn status_bar_bg () -> Color {
        Color::Rgb(28, 35, 25)
    }
}

pub trait FocusWrap<T> {
    fn wrap <'a, W: Render<Engine = Tui>> (self, focus: T, content: &'a W)
        -> impl Render<Engine = Tui> + 'a;
}

pub fn to_focus_command (input: &TuiInput) -> Option<FocusCommand> {
    use KeyCode::{Tab, BackTab, Up, Down, Left, Right, Enter, Esc};
    Some(match input.event() {
        key!(Tab)           => FocusCommand::Next,
        key!(Shift-Tab)     => FocusCommand::Prev,
        key!(BackTab)       => FocusCommand::Prev,
        key!(Shift-BackTab) => FocusCommand::Prev,
        key!(Up)            => FocusCommand::Up,
        key!(Down)          => FocusCommand::Down,
        key!(Left)          => FocusCommand::Left,
        key!(Right)         => FocusCommand::Right,
        key!(Enter)         => FocusCommand::Enter,
        key!(Esc)           => FocusCommand::Exit,
        _ => return None
    })
}

#[macro_export] macro_rules! impl_focus {
    ($Struct:ident $Focus:ident $Grid:expr $(=> [$self:ident : $update_focus:expr])?) => {
        impl HasFocus for $Struct {
            type Item = $Focus;
            /// Get the currently focused item.
            fn focused (&self) -> Self::Item {
                self.focus.inner()
            }
            /// Get the currently focused item.
            fn set_focused (&mut self, to: Self::Item) {
                self.focus.set_inner(to)
            }
            $(fn focus_updated (&mut $self) { $update_focus })?
        }
        impl HasEnter for $Struct {
            /// Get the currently focused item.
            fn entered (&self) -> bool {
                self.focus.is_entered()
            }
            /// Get the currently focused item.
            fn set_entered (&mut self, entered: bool) {
                if entered {
                    self.focus.to_entered()
                } else {
                    self.focus.to_focused()
                }
            }
        }
        impl FocusGrid for $Struct {
            fn focus_cursor (&self) -> (usize, usize) {
                self.cursor
            }
            fn focus_cursor_mut (&mut self) -> &mut (usize, usize) {
                &mut self.cursor
            }
            fn focus_layout (&self) -> &[&[$Focus]] {
                use $Focus::*;
                &$Grid
            }
        }
    }
}

pub trait StatusBar: Render<Engine = Tui> {
    type State: Send + Sync;
    fn hotkey_fg () -> Color where Self: Sized;
    fn update (&mut self, state: &Self::State) where Self: Sized;
    fn command (commands: &[[impl Render<Engine = Tui>;3]])
        -> impl Render<Engine = Tui> + '_
    where
        Self: Sized
    {
        let hotkey_fg = Self::hotkey_fg();
        Stack::right(move |add|{
            Ok(for [a, b, c] in commands.iter() {
                add(&row!(
                    " ",
                    widget(a),
                    widget(b).bold(true).fg(hotkey_fg),
                    widget(c),
                ))?;
            })
        })
    }

    fn with <'a> (state: &'a Self::State, content: impl Render<Engine=Tui>) -> impl Render<Engine=Tui>
        where Self: Sized, &'a Self::State: Into<Self>
    {
        Stack::up(move |add|{
            add(&state.into())?;
            add(&content)
        })
    }
}

fn content_with_menu_and_status <'a, A, S, C> (
    content:    &'a A,
    menu_bar:   &'a Option<MenuBar<Tui, S, C>>,
    status_bar: &'a Option<impl StatusBar>
) -> impl Render<Engine = Tui> + 'a
where
    A: Render<Engine = Tui>,
    S: Send + Sync + 'a,
    C: Command<S>
{
    let menus = menu_bar.as_ref().map_or_else(
        ||&[] as &[Menu<_, _, _>],
        |m|m.menus.as_slice()
    );
    Either(
        menu_bar.is_none(),
        Either(
            status_bar.is_none(),
            widget(content),
            Split::up(
                1,
                widget(status_bar.as_ref().unwrap()),
                widget(content)
            ),
        ),
        Split::down(
            1,
            row!(menu in menus.iter() => {
                row!(" ", menu.title.as_str(), " ")
            }),
            widget(content)
        )
    )
}
