use crate::*;

pub trait TryFromEdn<'a, T>: Sized {
    fn try_from_edn (state: &'a T, head: &Atom<impl AsRef<str>>, tail: &'a [Atom<impl AsRef<str>>]) ->
        Option<Self>;
}

pub trait TryIntoEdn<'a, T>: Sized {
    fn try_from_edn (state: &'a T, head: &Atom<impl AsRef<str>>, tail: &'a [Atom<impl AsRef<str>>]) ->
        Option<Self>;
}
