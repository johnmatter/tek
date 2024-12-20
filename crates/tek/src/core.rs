pub(crate) mod color;   pub(crate) use color::*;
pub(crate) mod command; pub(crate) use command::*;
pub(crate) mod engine;  pub(crate) use engine::*;
pub(crate) mod focus;   pub(crate) use focus::*;
pub(crate) mod input;   pub(crate) use input::*;
pub(crate) mod output;  pub(crate) use output::*;

pub use self::{
    engine::Engine,
    input::Handle,
    output::Render
};

/// Prototypal case of implementor macro.
/// Saves 4loc per data pats.
#[macro_export] macro_rules! from {
    ($(<$($lt:lifetime),+>)?|$state:ident:$Source:ty|$Target:ty=$cb:expr) => {
        impl $(<$($lt),+>)? From<$Source> for $Target {
            fn from ($state:$Source) -> Self { $cb }
        }
    };
}
