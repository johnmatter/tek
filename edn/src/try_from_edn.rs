use crate::*;

pub trait TryFromEdn<'a, T>: Sized {
    fn try_from_edn (state: &'a T, head: &EdnItem<impl AsRef<str>>, tail: &'a [EdnItem<impl AsRef<str>>]) ->
        Option<Self>;
}
