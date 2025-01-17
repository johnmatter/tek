use crate::*;
#[derive(Debug)] pub enum ParseError {
    Empty,
    Incomplete,
    Unexpected(char),
    Code(u8),
}
impl std::fmt::Display for ParseError {
    fn fmt (&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Empty => write!(f, "empty"),
            Self::Incomplete => write!(f, "incomplete"),
            Self::Unexpected(c) => write!(f, "unexpected '{c}'"),
            Self::Code(i) => write!(f, "error #{i}"),
        }
    }
}
impl std::error::Error for ParseError {}
