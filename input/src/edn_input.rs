use crate::*;

pub trait EdnInput: Input {
    fn matches_edn (&self, token: &str) -> bool;
    fn get_event <S: AsRef<str>> (_: &EdnItem<S>) -> Option<Self::Event> {
        None
    }
}
