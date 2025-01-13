use crate::*;

pub trait TryFromEdn<'a, T>: Sized {
    fn try_from_edn (state: &'a T, head: &EdnItem<&str>, tail: &'a [EdnItem<&str>]) ->
        Option<Self>;
}
