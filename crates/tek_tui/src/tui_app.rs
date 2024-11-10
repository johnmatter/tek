use crate::*;

pub struct App<E, T, C, S>
where
    E: Engine,
    T: Widget<Engine = E> + Handle<E> + Audio,
    C: Command<T>,
    S: Widget<Engine = E>
{
    state:      T,
    cursor:     (usize, usize),
    entered:    bool,
    menu_bar:   Option<MenuBar<E, T, C>>,
    status_bar: Option<S>
    history:    Vec<C>,
    size:       Measure<E>,
}

impl App<Tui, TransportView<Tui>, TransportViewCommand, TransportStatusBar> {
    fn new () -> Self {
        Self {
            state: TransportView {
                _engine:      Default::default(),
                state: Transport {
                    jack:      Default::default(),
                    transport: Default::default(),
                    clock:     Default::default(),
                    metronome: false
                }
            },
            cursor:      (0, 0),
            entered:     false,
            menu_bar:    None,
            status_bar:  None,
            history:     vec![],
            size:        Default::default(),
        }
    }
}
