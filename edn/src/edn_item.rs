use crate::*;
use std::sync::Arc;
#[derive(Default, Clone, PartialEq)] pub enum EdnItem {
    #[default] Nil,
    Num(usize),
    Sym(Arc<str>),
    Key(Arc<str>),
    Exp(Vec<EdnItem>),
}
impl EdnItem {
    pub fn read_all (mut source: &str) -> Result<Vec<Self>, ParseError> {
        let mut items = vec![];
        loop {
            if source.len() == 0 {
                break
            }
            let (remaining, token) = Token::chomp(source)?;
            match Self::read(token)? { Self::Nil => {}, item => items.push(item) };
            source = remaining
        }
        Ok(items)
    }
    pub fn read_one (source: &str) -> Result<(Self, &str), ParseError> {
        Ok({
            if source.len() == 0 {
                return Err(ParseError::Code(5))
            }
            let (remaining, token) = Token::chomp(source)?;
            (Self::read(token)?, remaining)
        })
    }
    pub fn read <'a> (token: Token<'a>) -> Result<Self, ParseError> {
        use Token::*;
        Ok(match token {
            Nil => EdnItem::Nil,
            Num(chars, index, length) =>
                Self::Num(Token::number(&chars[index..index+length])),
            Sym(chars, index, length) =>
                Self::Sym((&chars[index..index+length]).into()),
            Key(chars, index, length) =>
                Self::Key((&chars[index..index+length]).into()),
            Exp(chars, index, length, 0) =>
                Self::Exp(Self::read_all(&chars[index+1..(index+length).saturating_sub(1)])?),
            _ => panic!("unclosed delimiter")
        })
    }
}
impl Debug for EdnItem {
    fn fmt (&self, f: &mut Formatter<'_>) -> Result<(), FormatError> {
        use EdnItem::*;
        match self {
            Nil    => write!(f, "(nil)"),
            Num(u) => write!(f, "(num {u})"),
            Sym(u) => write!(f, "(sym {u:?})"),
            Key(u) => write!(f, "(key {u:?})"),
            Exp(e) => write!(f, "(exp {})",
                itertools::join(e.iter().map(|i|format!("{:?}", i)), ","))
        }
    }
}
impl Display for EdnItem {
    fn fmt (&self, f: &mut Formatter<'_>) -> Result<(), FormatError> {
        use EdnItem::*;
        use itertools::join;
        match self {
            Nil    => write!(f, ""),
            Num(u) => write!(f, "{u}"),
            Sym(u) => write!(f, "{u}"),
            Key(u) => write!(f, "{u}"),
            Exp(e) => write!(f, "({})", join(e.iter().map(|i|format!("{}", i)), " "))
        }
    }
}
impl<'a> TryFrom<Token<'a>> for EdnItem {
    type Error = ParseError;
    fn try_from (token: Token<'a>) -> Result<Self, Self::Error> {
        use Token::*;
        Ok(match token {
            Nil => Self::Nil,
            Num(chars, index, length) => Self::Num(Token::number(&chars[index..index+length])),
            Sym(chars, index, length) => Self::Sym((&chars[index..index+length]).into()),
            Key(chars, index, length) => Self::Key((&chars[index..index+length]).into()),
            Exp(chars, index, length, 0) => Self::Exp(Self::read_all(
                &chars[index+1..(index+length).saturating_sub(1)])?),
            _ => panic!("unclosed delimiter")
        })
    }
}
