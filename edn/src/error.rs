use crate::*;
use thiserror::Error;
pub type ParseResult<T> = Result<T, ParseError>;
#[derive(Error, Debug, Copy, Clone, PartialEq)] pub enum ParseError {
    #[error("parse failed: not implemented")]
    Unimplemented,
    #[error("parse failed: empty")]
    Empty,
    #[error("parse failed: incomplete")]
    Incomplete,
    #[error("parse failed: unexpected character '{0}'")]
    Unexpected(char), 
    #[error("parse failed: error #{0}")]
    Code(u8),
}
