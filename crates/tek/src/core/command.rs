use crate::*;

#[macro_export] macro_rules! command {
    (|$self:ident:$Command:ty,$state:ident:$State:ty|$handler:expr) => {
        impl Command<$State> for $Command {
            fn execute ($self, $state: &mut $State) -> Perhaps<Self> {
                Ok($handler)
            }
        }
    }
}

#[macro_export] macro_rules! input_to_command {
    ($Command:ty: <$Engine:ty>|$state:ident:$State:ty,$input:ident|$handler:expr) => {
        impl InputToCommand<$Engine, $State> for $Command {
            fn input_to_command ($state: &$State, $input: &<$Engine as Engine>::Input) -> Option<Self> {
                Some($handler)
            }
        }
    }
}

#[derive(Clone)]
pub enum NextPrev {
    Next,
    Prev,
}

pub trait Execute<T> {
    fn command (&mut self, command: T) -> Perhaps<T>;
}

pub trait Command<S>: Send + Sync + Sized {
    fn execute (self, state: &mut S) -> Perhaps<Self>;
}
pub fn delegate <B, C: Command<S>, S> (
    cmd:   C,
    wrap:  impl Fn(C)->B,
    state: &mut S,
) -> Perhaps<B> {
    Ok(cmd.execute(state)?.map(|x|wrap(x)))
}

pub trait InputToCommand<E: Engine, S>: Command<S> + Sized {
    fn input_to_command (state: &S, input: &E::Input) -> Option<Self>;
    fn execute_with_state (state: &mut S, input: &E::Input) -> Perhaps<bool> {
        Ok(if let Some(command) = Self::input_to_command(state, input) {
            let _undo = command.execute(state)?;
            Some(true)
        } else {
            None
        })
    }
}
pub struct MenuBar<E: Engine, S, C: Command<S>> {
    pub menus: Vec<Menu<E, S, C>>,
    pub index: usize,
}
impl<E: Engine, S, C: Command<S>> MenuBar<E, S, C> {
    pub fn new () -> Self { Self { menus: vec![], index: 0 } }
    pub fn add (mut self, menu: Menu<E, S, C>) -> Self {
        self.menus.push(menu);
        self
    }
}
pub struct Menu<E: Engine, S, C: Command<S>> {
    pub title: String,
    pub items: Vec<MenuItem<E, S, C>>,
    pub index: Option<usize>,
}
impl<E: Engine, S, C: Command<S>> Menu<E, S, C> {
    pub fn new (title: impl AsRef<str>) -> Self {
        Self {
            title: title.as_ref().to_string(),
            items: vec![],
            index: None,
        }
    }
    pub fn add (mut self, item: MenuItem<E, S, C>) -> Self {
        self.items.push(item);
        self
    }
    pub fn sep (mut self) -> Self {
        self.items.push(MenuItem::sep());
        self
    }
    pub fn cmd (mut self, hotkey: &'static str, text: &'static str, command: C) -> Self {
     self.items.push(MenuItem::cmd(hotkey, text, command));
        self
    }
    pub fn off (mut self, hotkey: &'static str, text: &'static str) -> Self {
        self.items.push(MenuItem::off(hotkey, text));
        self
    }
}
pub enum MenuItem<E: Engine, S, C: Command<S>> {
    /// Unused.
    __(PhantomData<E>, PhantomData<S>),
    /// A separator. Skip it.
    Separator,
    /// A menu item with command, description and hotkey.
    Command(&'static str, &'static str, C),
    /// A menu item that can't be activated but has description and hotkey
    Disabled(&'static str, &'static str)
}
impl<E: Engine, S, C: Command<S>> MenuItem<E, S, C> {
    pub fn sep () -> Self {
        Self::Separator
    }
    pub fn cmd (hotkey: &'static str, text: &'static str, command: C) -> Self {
        Self::Command(hotkey, text, command)
    }
    pub fn off (hotkey: &'static str, text: &'static str) -> Self {
        Self::Disabled(hotkey, text)
    }
}
