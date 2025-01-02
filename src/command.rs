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
    ($Command:ty: <$Engine:ty>|$state:ident:$State:ty,$input:ident|$handler:expr) => {
        impl InputToCommand<$Engine, $State> for $Command {
            fn input_to_command ($state: &$State, $input: &<$Engine as Engine>::Input) -> Option<Self> {
                Some($handler)
            }
        }
    }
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

pub type KeyMapping<const N: usize, E, T, U> = [(E, &'static dyn Fn(&T)->U);N];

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
