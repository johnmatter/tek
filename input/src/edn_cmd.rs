use crate::*;
use EdnItem::*;
use std::marker::PhantomData;

/// Turns an EDN symbol sequence into a command enum variant.
pub trait EdnCommand<C>: Command<C> {
    fn from_edn <'a> (state: &C, head: &EdnItem<&str>, tail: &'a [EdnItem<String>]) -> Self;
    fn get_isize (state: &C, item: &EdnItem<&str>) -> Option<isize> {
        None
    }
    fn get_usize (state: &C, item: &EdnItem<&str>) -> Option<usize> {
        None
    }
    fn get_bool  (state: &C, item: &EdnItem<&str>) -> Option<usize> {
        None
    }
}

pub trait EdnInput: Input {
    fn matches (&self, token: &str) -> bool;
    fn get_event <S: AsRef<str>> (_: &EdnItem<S>) -> Option<Self::Event> {
        None
    }
}

pub struct EdnKeymap(pub Vec<EdnItem<String>>);

impl EdnKeymap {
    pub fn command <C, D: Command<C>, E: EdnCommand<C>, I: EdnInput> (&self, state: &C, input: &I) -> Option<E> {
        for item in self.0.iter() {
            if let Exp(items) = item {
                match items.as_slice() {
                    [Sym(a), b, c @ ..] => if input.matches(a.as_str()) {
                        return Some(E::from_edn(state, &b.to_ref(), c))
                    },
                    _ => unreachable!()
                }
            } else {
                unreachable!()
            }
        }
        None
    }
}
