use crate::*;
use self::Value::*;
#[derive(Debug, Copy, Clone, Default, PartialEq)] pub struct Token<'a> {
    pub source: &'a str,
    pub start:  usize, 
    pub length: usize,
    pub value: Value<'a>,
}
#[derive(Debug, Copy, Clone, Default, PartialEq)] pub enum Value<'a> {
    #[default] Nil,
    Err(ParseError),
    Num(usize),
    Sym(&'a str),
    Key(&'a str),
    Exp(usize, TokenIter<'a>),
}
impl<'a> Token<'a> {
    pub const fn new (source: &'a str, value: Value<'a>, start: usize, length: usize) -> Self {
        Self { source, value, start, length }
    }
    pub const fn end (&self) -> usize {
        self.start + self.length
    }
    pub const fn slice (&'a self) -> &'a str {
        self.slice_source(self.source)
        //str_range(self.source, self.start, self.end())
    }
    pub const fn slice_source <'b> (&'a self, source: &'b str) -> &'b str {
        str_range(source, self.start, self.end())
    }
    pub const fn value (&self) -> Value {
        self.value
    }
    pub const fn error (self, error: ParseError) -> Self {
        Self { value: Value::Err(error), ..self }
    }
    pub const fn grow (self) -> Self {
        Self { length: self.length + 1, ..self }
    }
    pub const fn grow_in (self) -> Self {
        match self.value {
            Value::Exp(depth, source) => Self {
                value: Value::Exp(depth + 1, TokenIter(self.grow().slice_source(source.0))),
                ..self.grow()
            },
            _ => self.grow()
        }
    }
    pub const fn grow_out (self) -> Self {
        match self.value {
            Value::Exp(depth, source) => match depth {
                0 => self.error(Unexpected(')')),
                d => Self {
                    value: Value::Exp(d - 1, TokenIter(self.grow().slice_source(source.0))),
                    ..self.grow()
                }
            },
            _ => self.grow()
        }
    }
}
