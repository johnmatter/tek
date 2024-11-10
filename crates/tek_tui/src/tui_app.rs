use crate::*;

pub struct App<T, E, C, U, A, S>
where
    E: Engine,
    C: Command<T>,
    U: From<Arc<RwLock<T>>> + Widget<Engine = E> + Handle<E>,
    A: From<Arc<RwLock<T>>> + Audio,
    S: From<Arc<RwLock<T>>> + StatusBar<E>
{
    cursor:     (usize, usize),
    entered:    bool,
    menu_bar:   Option<MenuBar<E, T, C>>,
    status_bar: Option<S>,
    history:    Vec<C>,
    size:       Measure<E>,
    ui:         U,
    audio:      A,
    model:      Arc<RwLock<T>>,
}

impl<T, E, C, U, A, S> From<T> for App<T, E, C, U, A, S>
where
    E: Engine,
    C: Command<T>,
    U: From<Arc<RwLock<T>>> + Widget<Engine = E> + Handle<E>,
    A: From<Arc<RwLock<T>>> + Audio,
    S: From<Arc<RwLock<T>>> + Widget<Engine = E>
{
    fn from (model: T) -> Self {
        let model = Arc::new(RwLock::new(model));
        Self {
            cursor:     (0, 0),
            entered:    false,
            menu_bar:   None,
            status_bar: None,
            history:    vec![],
            size:       (0, 0).into(),
            ui:         U::from(model.clone()),
            audio:      A::from(model.clone()),
            model,
        }
    }
}
