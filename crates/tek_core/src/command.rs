use crate::*;

pub trait Command<S>: Sized {
    fn run (&self, state: &mut S) -> Perhaps<Self>;
}
pub trait MatchInput<E: Engine, S>: Sized {
    fn match_input (state: &S, input: &E::Input) -> Option<Self>;
}
pub struct Menu<E: Engine, S: Handle<E>, C: Command<S>> {
    pub items: Vec<MenuItem<E, S, C>>,
    pub index: usize,
}
impl<E: Engine, S: Handle<E>, C: Command<S>> Menu<E, S, C> {
    pub const fn item (command: C, name: &'static str, key: &'static str) -> MenuItem<E, S, C> {
        MenuItem::Command(command, name, key)
    }
}
pub enum MenuItem<E: Engine, S: Handle<E>, C: Command<S>> {
    /// Unused.
    __(PhantomData<E>, PhantomData<S>),
    /// A separator. Skip it.
    Separator,
    /// A menu item with command, description and hotkey.
    Command(C, &'static str, &'static str)
}
impl<E: Engine, S: Handle<E>, C: Command<S>> MenuItem<E, S, C> {
    pub fn sep () -> Self {
        Self::Separator
    }
    pub fn cmd (command: C, text: &'static str, hotkey: &'static str) -> Self {
        Self::Command(command, text, hotkey)
    }
}
