use crate::*;

use std::sync::{Arc, RwLock};
use std::collections::BTreeMap;

pub use clojure_reader::edn::Edn;

/// EDN parsing helper.
#[macro_export] macro_rules! edn {
    ($edn:ident { $($pat:pat => $expr:expr),* $(,)? }) => {
        match $edn { $($pat => $expr),* }
    };
    ($edn:ident in $args:ident { $($pat:pat => $expr:expr),* $(,)? }) => {
        for $edn in $args {
            edn!($edn { $($pat => $expr),* })
        }
    };
}

pub trait FromEdn<C>: Sized {
    const ID: &'static str;
    fn from_edn (context: C, expr: &[Edn<'_>]) -> Usually<Self>;
}

/// Implements the [FromEdn] trait.
#[macro_export] macro_rules! from_edn {
    ($id:expr => |$context:tt:$Context:ty, $args:ident| -> $T:ty $body:block) => {
        impl FromEdn<$Context> for $T {
            const ID: &'static str = $id;
            fn from_edn <'e> ($context: $Context, $args: &[Edn<'e>]) -> Usually<Self> {
                $body
            }
        }
    }
}

