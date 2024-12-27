use crate::*;
use ::crossterm::event::*;

pub struct TuiInput {
    pub(crate) exited: Arc<AtomicBool>,
    pub(crate) event: TuiEvent,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TuiEvent {
    /// Terminal input
    Input(Event),
    /// JACK notification
    _Jack(JackEvent)
}

impl Input<Tui> for TuiInput {
    type Event = TuiEvent;
    fn event (&self) -> &TuiEvent {
        &self.event
    }
    fn is_done (&self) -> bool {
        self.exited.fetch_and(true, Relaxed)
    }
    fn done (&self) {
        self.exited.store(true, Relaxed);
    }
}

#[macro_export] macro_rules! key_pat {
    (Ctrl-Alt-$code:pat) => { key_event_pat!($code, KeyModifiers::CONTROL | KeyModifiers::ALT) };
    (Ctrl-$code:pat)     => { key_event_pat!($code, KeyModifiers::CONTROL) };
    (Alt-$code:pat)      => { key_event_pat!($code, KeyModifiers::ALT) };
    (Shift-$code:pat)    => { key_event_pat!($code, KeyModifiers::SHIFT) };
    ($code:pat)          => { TuiEvent::Input(crossterm::event::Event::Key(KeyEvent {
        code:      $code,
        modifiers: KeyModifiers::NONE,
        kind:      KeyEventKind::Press,
        state:     KeyEventState::NONE
    })) };
}

#[macro_export] macro_rules! key_event_pat {
    ($code:pat) => {
        TuiEvent::Input(crossterm::event::Event::Key(KeyEvent {
            code:      $code,
            modifiers: KeyModifiers::NONE,
            kind:      KeyEventKind::Press,
            state:     KeyEventState::NONE
        }))
    };
    ($code:pat, $modifiers: pat) => {
        TuiEvent::Input(crossterm::event::Event::Key(KeyEvent {
            code:      $code,
            modifiers: $modifiers,
            kind:      KeyEventKind::Press,
            state:     KeyEventState::NONE
        }))
    };
}

pub struct EventMap<'a, const N: usize, E, T, U>(
    pub [(E, &'a dyn Fn(T) -> U); N],
    pub Option<&'a dyn Fn(T) -> U>,
);

impl<'a, const N: usize, E: PartialEq, T, U> EventMap<'a, N, E, T, U> {
    pub fn handle (&self, context: T, event: &E) -> Option<U> {
        for (binding, handler) in self.0.iter() {
            if event == binding {
                return Some(handler(context))
            }
        }
        return None
    }
}

#[macro_export] macro_rules! event_map {
    ($events:expr) => {
        EventMap($events, None)
    };
    ($events:expr, $default: expr) => {
        EventMap($events, $default)
    };
}

#[macro_export] macro_rules! event_map_input_to_command {
    ($Engine:ty: $Model:ty: $Command:ty: $EventMap:expr) => {
        input_to_command!($Command: <$Engine>|state: $Model, input|{
            event_map!($EventMap).handle(state, input.event())?
        });
    }
}

pub(crate) type KeyMapping<const N: usize, T> = [(TuiEvent, &'static dyn Fn(&T)->PhraseCommand);N];

#[macro_export] macro_rules! kexp {
    (Ctrl-Alt-$code:ident) => { key_event_expr!($code, KeyModifiers::from_bits(0b0000_0110).unwrap()) };
    (Ctrl-$code:ident)     => { key_event_expr!($code, KeyModifiers::CONTROL) };
    (Alt-$code:ident)      => { key_event_expr!($code, KeyModifiers::ALT) };
    (Shift-$code:ident)    => { key_event_expr!($code, KeyModifiers::SHIFT) };
    ($code:ident)          => { key_event_expr!($code) };
    ($code:expr)           => { key_event_expr!($code) };
}

#[macro_export] macro_rules! key_expr {
    (Ctrl-Alt-$code:ident) => { key_event_expr!($code, KeyModifiers::CONTROL | KeyModifiers::ALT) };
    (Ctrl-$code:ident)     => { key_event_expr!($code, KeyModifiers::CONTROL) };
    (Alt-$code:ident)      => { key_event_expr!($code, KeyModifiers::ALT) };
    (Shift-$code:ident)    => { key_event_expr!($code, KeyModifiers::SHIFT) };
    ($code:ident)          => { key_event_expr!($code) };
}

#[macro_export] macro_rules! key_event_expr {
    ($code:expr, $modifiers: expr) => {
        TuiEvent::Input(crossterm::event::Event::Key(KeyEvent {
            code:      $code,
            modifiers: $modifiers,
            kind:      KeyEventKind::Press,
            state:     KeyEventState::NONE
        }))
    };
    ($code:expr) => {
        TuiEvent::Input(crossterm::event::Event::Key(KeyEvent {
            code:      $code,
            modifiers: KeyModifiers::NONE,
            kind:      KeyEventKind::Press,
            state:     KeyEventState::NONE
        }))
    };
}

/*
/// Define a key
pub const fn key (code: KeyCode) -> KeyEvent {
    let modifiers = KeyModifiers::NONE;
    let kind      = KeyEventKind::Press;
    let state     = KeyEventState::NONE;
    KeyEvent { code, modifiers, kind, state }
}

/// Add Ctrl modifier to key
pub const fn ctrl (key: KeyEvent) -> KeyEvent {
    KeyEvent { modifiers: key.modifiers.union(KeyModifiers::CONTROL), ..key }
}

/// Add Alt modifier to key
pub const fn alt (key: KeyEvent) -> KeyEvent {
    KeyEvent { modifiers: key.modifiers.union(KeyModifiers::ALT), ..key }
}

/// Add Shift modifier to key
pub const fn shift (key: KeyEvent) -> KeyEvent {
    KeyEvent { modifiers: key.modifiers.union(KeyModifiers::SHIFT), ..key }
}

/// Define a keymap
#[macro_export] macro_rules! keymap {
    ($T:ty { $([$k:ident $(($char:literal))?, $m:ident, $n: literal, $d: literal, $f: expr]),* $(,)? }) => {
        &[
            $((KeyCode::$k $(($char))?, KeyModifiers::$m, $n, $d, &$f as KeyHandler<$T>)),*
        ] as &'static [KeyBinding<$T>]
    }
}

*/

/*

impl TuiInput {
    // TODO remove
    pub fn handle_keymap <T> (&self, state: &mut T, keymap: &KeyMap<T>) -> Usually<bool> {
        match self.event() {
            TuiEvent::Input(Key(event)) => {
                for (code, modifiers, _, _, command) in keymap.iter() {
                    if *code == event.code && modifiers.bits() == event.modifiers.bits() {
                        return command(state)
                    }
                }
            },
            _ => {}
        };
        Ok(false)
    }
}

pub type KeyHandler<T> = &'static dyn Fn(&mut T)->Usually<bool>;

pub type KeyBinding<T> = (KeyCode, KeyModifiers, &'static str, &'static str, KeyHandler<T>);

pub type KeyMap<T> = [KeyBinding<T>];

*/
