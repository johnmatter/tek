use crate::*;
use EdnItem::*;

pub trait EdnInput: Input {
    fn matches (&self, token: &str) -> bool;
    fn get_event <S: AsRef<str>> (_: &EdnItem<S>) -> Option<Self::Event> {
        None
    }
}
