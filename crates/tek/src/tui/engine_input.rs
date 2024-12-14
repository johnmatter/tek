use crate::*;
use Ordering::Relaxed;
use ::crossterm::event::*;

pub struct TuiInput {
    pub(crate) exited: Arc<AtomicBool>,
    pub(crate) event: TuiEvent,
}

#[derive(Debug, Clone)]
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

//#[macro_export] macro_rules! key_pat {
//}
//#[macro_export] macro_rules! key_expr {
//}

/// Define key pattern in key match statement
#[macro_export] macro_rules! key {
    (Ctrl-Alt-$code:pat) => { TuiEvent::Input(crossterm::event::Event::Key(KeyEvent { code: $code,
        modifiers: KeyModifiers::CONTROL | KeyModifiers::ALT,
        kind:      KeyEventKind::Press,
        state:     KeyEventState::NONE
    })) };
    (Ctrl-Alt-$code:expr) => { TuiEvent::Input(crossterm::event::Event::Key(KeyEvent { code: $code,
        modifiers: KeyModifiers::CONTROL | KeyModifiers::ALT,
        kind:      KeyEventKind::Press,
        state:     KeyEventState::NONE
    })) };

    (Ctrl-$code:pat)   => { TuiEvent::Input(crossterm::event::Event::Key(KeyEvent { code: $code,
        modifiers: KeyModifiers::CONTROL, kind: KeyEventKind::Press, state: KeyEventState::NONE
    })) };

    (Ctrl-$code:expr)  => { TuiEvent::Input(crossterm::event::Event::Key(KeyEvent { code: $code,
        modifiers: KeyModifiers::CONTROL, kind: KeyEventKind::Press, state: KeyEventState::NONE
    })) };

    (Alt-$code:pat)    => { TuiEvent::Input(crossterm::event::Event::Key(KeyEvent { code: $code,
        modifiers: KeyModifiers::ALT,     kind: KeyEventKind::Press, state: KeyEventState::NONE
    })) };
    (Alt-$code:expr)   => { TuiEvent::Input(crossterm::event::Event::Key(KeyEvent { code: $code,
        modifiers: KeyModifiers::ALT,     kind: KeyEventKind::Press, state: KeyEventState::NONE
    })) };

    (Shift-$code:pat)  => { TuiEvent::Input(crossterm::event::Event::Key(KeyEvent { code: $code,
        modifiers: KeyModifiers::SHIFT,   kind: KeyEventKind::Press, state: KeyEventState::NONE
    })) };
    (Shift-$code:expr) => { TuiEvent::Input(crossterm::event::Event::Key(KeyEvent { code: $code,
        modifiers: KeyModifiers::SHIFT,   kind: KeyEventKind::Press, state: KeyEventState::NONE
    })) };
    ($code:pat)        => { TuiEvent::Input(crossterm::event::Event::Key(KeyEvent { code: $code,
        modifiers: KeyModifiers::NONE,    kind: KeyEventKind::Press, state: KeyEventState::NONE
    })) };
    ($code:expr)       => { TuiEvent::Input(crossterm::event::Event::Key(KeyEvent { code: $code,
        modifiers: KeyModifiers::NONE,    kind: KeyEventKind::Press, state: KeyEventState::NONE
    })) };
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
