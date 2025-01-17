use crate::*;
use std::sync::Arc;
#[derive(Default, Clone, PartialEq)] pub enum EdnItem<T> {
    #[default] Nil,
    Num(usize),
    Sym(T),
    Key(T),
    Exp(Vec<EdnItem<T>>),
}
impl<'a, T: 'a> EdnItem<T> {
    pub fn transform <U: 'a, F: Fn(&'a T)->U + Clone> (&'a self, f: F) -> EdnItem<U> {
        use EdnItem::*;
        match self {
            Nil => Nil,
            Num(n) => Num(*n),
            Sym(t) => Sym(f(t)),
            Key(t) => Key(f(t)),
            Exp(e) => Exp(e.iter().map(|i|i.transform(f.clone())).collect())
        }
    }
}
impl<'a, T: AsRef<str>> EdnItem<T> {
    pub fn to_ref (&'a self) -> EdnItem<&'a str> {
        self.transform(|t|t.as_ref())
    }
    pub fn to_arc (&'a self) -> EdnItem<Arc<str>> {
        self.transform(|t|t.as_ref().into())
    }
}
impl<'a> EdnItem<Arc<str>> {
    pub fn read_all (mut source: &'a str) -> Result<Vec<Self>, ParseError> {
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
    pub fn read_one (source: &'a str) -> Result<(Self, &'a str), ParseError> {
        Ok({
            if source.len() == 0 {
                return Err(ParseError::Code(5))
            }
            let (remaining, token) = Token::chomp(source)?;
            (Self::read(token)?, remaining)
        })
    }
    pub fn read (token: Token<'a>) -> Result<Self, ParseError> {
        use EdnItem::*;
        Ok(match token {
            Token::Nil => Nil,
            Token::Num(_, _, _) => Num(Token::number(token.string())),
            Token::Sym(_, _, _) => Sym(token.string().into()),
            Token::Key(_, _, _) => Key(token.string().into()),
            Token::Exp(_, _, _, 0) => Exp(EdnItem::read_all(token.string())?),
            _ => panic!("unclosed delimiter")
        })
    }
}
impl<T: Debug> Debug for EdnItem<T> {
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
impl<T: Display> Display for EdnItem<T> {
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
