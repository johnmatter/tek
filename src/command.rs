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

pub trait Command<S>: Send + Sync + Sized {
    fn execute (self, state: &mut S) -> Perhaps<Self>;
    fn delegate <T> (self, state: &mut S, wrap: impl Fn(Self)->T) -> Perhaps<T> {
        Ok(self.execute(state)?.map(wrap))
    }
}

#[macro_export] macro_rules! input_to_command {
    ($Command:ty: |$state:ident:$State:ty, $input:ident:$Input:ty| $handler:expr) => {
        impl InputToCommand<$Input, $State> for $Command {
            fn input_to_command ($state: &$State, $input: &$Input) -> Option<Self> {
                Some($handler)
            }
        }
    }
}

pub trait InputToCommand<I, S>: Command<S> + Sized {
    fn input_to_command (state: &S, input: &I) -> Option<Self>;
    fn execute_with_state (state: &mut S, input: &I) -> Perhaps<bool> {
        Ok(if let Some(command) = Self::input_to_command(state, input) {
            let _undo = command.execute(state)?;
            Some(true)
        } else {
            None
        })
    }
}

pub type KeyMapping<const N: usize, E, T, U> = [(E, &'static dyn Fn(&T)->U);N];

pub struct EventMap<'a, S, I: PartialEq, C> {
    pub bindings: &'a [(I, &'a dyn Fn(&S) -> Option<C>)],
    pub fallback: Option<&'a dyn Fn(&S, &I) -> Option<C>>
}

impl<'a, S, I: PartialEq, C> EventMap<'a, S, I, C> {
    pub fn handle (&self, state: &S, input: &I) -> Option<C> {
        for (binding, handler) in self.bindings.iter() {
            if input == binding {
                return handler(state)
            }
        }
        if let Some(fallback) = self.fallback {
            fallback(state, input)
        } else {
            None
        }
    }
}

#[macro_export] macro_rules! event_map {
    ($events:expr) => {
        EventMap { bindings: $events, fallback: None }
    };
    ($events:expr, $default: expr) => {
        EventMap { bindings: $events, fallback: Some($default) }
    };
}

#[macro_export] macro_rules! event_map_input_to_command {
    ($Input:ty: $Model:ty: $Command:ty: $EventMap:expr) => {
        input_to_command!($Command: |state: $Model, input: $Input|{
            event_map!($EventMap).handle(state, input)?
        });
    }
}

#[macro_export] macro_rules! keymap {
    (
        $KEYS:ident: |$state:ident: $State:ty, $input:ident: $Input:ty| $Command:ty
        { $($key:expr => $handler:expr),* $(,)? } $(,)?
    ) => {
        pub const $KEYS: EventMap<'static, $State, $Input, $Command> = EventMap {
            fallback: None,
            bindings: &[ $(($key, &|$state|Some($handler)),)* ]
        };
        input_to_command!($Command: |state: $State, input: $Input|{
            $KEYS.handle(state, input)?
        });
    };
    (
        $KEYS:ident: |$state:ident: $State:ty, $input:ident: $Input:ty| $Command:ty
        { $($key:expr => $handler:expr),* $(,)? },
        $default:expr
    ) => {
        pub const $KEYS: EventMap<'static, $State, $Input, $Command> = EventMap {
            fallback: Some(&|$state, $input|$default),
            bindings: &[ $(($key, &|$state|Some($handler)),)* ]
        };
        input_to_command!($Command: |state: $State, input: $Input|{
            $KEYS.handle(state, input)?
        });
    };
}
