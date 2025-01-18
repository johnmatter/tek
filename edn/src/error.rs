use crate::*;
pub type ParseResult<T> = Result<T, ParseError>;
#[derive(Debug, Copy, Clone, PartialEq)] pub enum ParseError {
    Unimplemented,
    Empty,
    Incomplete,
    Unexpected(char), 
    Code(u8),
}
impl Error for ParseError {}
impl Display for ParseError {
    fn fmt (&self, f: &mut Formatter) -> FormatResult {
        match self {
            Unimplemented => write!(f, "unimplemented"),
            Empty         => write!(f, "empty"),
            Incomplete    => write!(f, "incomplete"),
            Unexpected(c) => write!(f, "unexpected '{c}'"),
            Code(i)       => write!(f, "error #{i}"),
        }
    }
}
