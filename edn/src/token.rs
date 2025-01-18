use crate::*;
//use std::iter::IntoIterator;
use konst::iter::{ConstIntoIter, IsIteratorKind};
use konst::string::{split_at, str_range, char_indices};
use itertools::join;
use self::ParseError::*;
use self::TokenKind::*;
type TokenResult<'a> = Result<Token<'a>, ParseError>;
#[derive(Debug)] pub enum ParseError {
    Unimplemented, Empty, Incomplete, Unexpected(char), Code(u8),
}
impl std::fmt::Display for ParseError {
    fn fmt (&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Unimplemented => write!(f, "unimplemented"),
            Empty         => write!(f, "empty"),
            Incomplete    => write!(f, "incomplete"),
            Unexpected(c) => write!(f, "unexpected '{c}'"),
            Code(i)       => write!(f, "error #{i}"),
        }
    }
}
impl std::error::Error for ParseError {}
macro_rules! iterate {
    ($expr:expr => $arg: pat => $body:expr) => {
        let mut iter = $expr;
        while let Some(($arg, next)) = iter.next() {
            $body;
            iter = next;
        }
    }
}
#[derive(Clone, PartialEq)] pub struct TokensIterator<'a>(&'a str);
impl<'a> Iterator for TokensIterator<'a> {
    type Item = TokenResult<'a>;
    fn next (&mut self) -> Option<TokenResult<'a>> { self.next_mut().map(|(result, _)|result) }
}
impl<'a> ConstIntoIter for TokensIterator<'a> {
    type Kind = IsIteratorKind;
    type Item = Token<'a>;
    type IntoIter = Self;
}
impl<'a> TokensIterator<'a> {
    pub const fn new (source: &'a str) -> Self { Self(source) }
    pub const fn split (&self, index: usize) -> Self { Self(split_at(self.0, index).1) }
    pub const fn next (mut self) -> Option<(TokenResult<'a>, Self)> {
        Self::next_mut(&mut self)
    }
    pub const fn next_mut (&mut self) -> Option<(TokenResult<'a>, Self)> {
        let mut token: Token<'a> = Token::new(self.0, Nil, 0, 0, 0);
        iterate!(char_indices(self.0) => (index, c) => token = match token.kind() {
            Nil => match c {
                '('                => Token::new(self.0, Exp, index, 1, 1),
                ':'|'@'            => Token::new(self.0, Sym, index, 1, 0),
                '0'..='9'          => Token::new(self.0, Num, index, 1, 0),
                '/'|'a'..='z'      => Token::new(self.0, Key, index, 1, 0),
                ' '|'\n'|'\r'|'\t' => token.grow(),
                _ => return Some((Err(Unexpected(c)), self.split(token.end())))
            },
            Num => match c {
                '0'..='9' => token.grow(),
                ' '|'\n'|'\r'|'\t' => return Some((Ok(token), self.split(token.end()))),
                _ => return Some((Err(Unexpected(c)), self.split(token.end())))
            },
            Sym => match c {
                'a'..='z'|'0'..='9'|'-' => token.grow(),
                ' '|'\n'|'\r'|'\t' => return Some((Ok(token), self.split(token.end()))),
                _ => return Some((Err(Unexpected(c)), self.split(token.end())))
            },
            Key => match c {
                'a'..='z'|'0'..='9'|'-'|'/' => token.grow(),
                ' '|'\n'|'\r'|'\t' => return Some((Ok(token), self.split(token.end()))),
                _ => return Some((Err(Unexpected(c)), self.split(token.end())))
            },
            Exp => match token.depth {
                0 => return Some((Ok(token), Self(split_at(self.0, token.end()).1))),
                _ => match c {
                    ')' => match token.grow_out() {
                        Ok(token) => token,
                        Err(e) => return Some((Err(e), self.split(token.end())))
                    },
                    '(' => token.grow_in(),
                     _  => token.grow(),
                }
            },
        });
        match token.kind() { Nil => None, _ => Some((Err(ParseError::Incomplete), self.split(token.end()))) }
    }
}
#[derive(Debug, Copy, Clone, Default, PartialEq)] pub enum TokenKind {
    #[default] Nil, Num, Sym, Key, Exp
}
#[derive(Debug, Copy, Clone, Default, PartialEq)] pub struct Token<'a> {
    source: &'a str,
    kind:   TokenKind,
    start:  usize,
    length: usize,
    depth:  usize,
}
impl<'a> Token<'a> {
    pub const fn new (
        source: &'a str, kind: TokenKind, start: usize, length: usize, depth: usize
    ) -> Self {
        Self { source, kind, start, length, depth }
    }
    pub const fn end (&self) -> usize { self.start + self.length }
    pub const fn slice (&'a self) -> &'a str {
        self.slice_source(self.source)
        //str_range(self.source, self.start, self.end())
    }
    pub const fn slice_source <'b> (&'a self, source: &'b str) -> &'b str {
        str_range(source, self.start, self.end())
    }
    pub const fn kind (&self) -> TokenKind { Nil }
    pub const fn grow (self) -> Self {
        Self { length: self.length + 1, ..self }
    }
    pub const fn grow_in (self) -> Self {
        Self { length: self.length + 1, depth: self.depth + 1, ..self }
    }
    pub const fn grow_out (self) -> Result<Self, ParseError> {
        match self.depth {
            0 => Err(Unexpected(')')),
            d => Ok(Self { length: self.length + 1, depth: d - 1, ..self })
        }
    }
    pub const fn to_ref_atom (&self, source: &'a str) -> Result<RefAtom<'a>, ParseError> {
        match self.kind {
            Nil => Err(ParseError::Empty),
            Num => match to_number(self.slice_source(source)) {
                Err(e) => Err(e),
                Ok(n) => Ok(RefAtom::Num(n)),
            },
            Sym => Ok(RefAtom::Sym(self.slice_source(source))),
            Key => Ok(RefAtom::Key(self.slice_source(source))),
            Exp => Ok(
                RefAtom::Exp(RefAtomsIterator(TokensIterator::new(self.slice_source(source))))
            )
        }
    }
}
const fn to_number (digits: &str) -> Result<usize, ParseError> {
    let mut value = 0;
    iterate!(char_indices(digits) => (_, c) => match to_digit(c) {
        Ok(digit) => value = 10 * value + digit,
        Err(e) => return Err(e)
    });
    Ok(value)
}
const fn to_digit (c: char) -> Result<usize, ParseError> {
    Ok(match c {
        '0' => 0, '1' => 1, '2' => 2, '3' => 3, '4' => 4,
        '5' => 5, '6' => 6, '7' => 7, '8' => 8, '9' => 9,
        _ => return Err(Unexpected(c))
    })
}
pub trait Atom: Sized {
    fn kind (&self) -> TokenKind;
    fn text (&self) -> &str;
    fn num  (&self) -> usize;
}
#[derive(Clone, PartialEq)] pub enum RefAtom<'a> {
    Num(usize),
    Sym(&'a str),
    Key(&'a str),
    Exp(RefAtomsIterator<'a>),
}
type RefAtomResult<'a> = Result<RefAtom<'a>, ParseError>;
#[derive(Clone, PartialEq)] pub struct RefAtomsIterator<'a>(TokensIterator<'a>);
impl<'a> Iterator for RefAtomsIterator<'a> {
    type Item = RefAtomResult<'a>;
    fn next (&mut self) -> Option<RefAtomResult<'a>> {
        Some(if let Some(result) = Iterator::next(&mut self.0) {
            match result { Ok(token) => token.to_ref_atom(self.0.0), Err(e) => Err(e), }
        } else {
            return None
        })
    }
}
impl<'a> RefAtom<'a> {
    pub fn to_arc_atom (&self) -> ArcAtom {
        todo!()
    }
    pub fn read_all <'b: 'a> (source: &'b str)
        -> impl Iterator<Item = Result<RefAtom<'b>, ParseError>> + 'b
    {
        TokensIterator::new(source).map(move |result|match result {
            Ok(token) => token.to_ref_atom(source), Err(e) => Err(e),
        })
    }
}
impl<'a> Atom for RefAtom<'a> {
    fn kind (&self) -> TokenKind {
        match self {
            Self::Num(_) => TokenKind::Num,
            Self::Sym(_) => TokenKind::Sym,
            Self::Key(_) => TokenKind::Key,
            Self::Exp(_) => TokenKind::Exp,
        }
    }
    fn text (&self) -> &str {
        match self {
            Self::Num(_)|Self::Exp(_) => "",
            Self::Sym(s) => s,
            Self::Key(k) => k,
        }
    }
    fn num (&self) -> usize {
        match self {
            Self::Num(n) => *n,
            _ => 0
        }
    }
}
impl<'a> Debug for RefAtom<'a> {
    fn fmt (&self, f: &mut Formatter<'_>) -> Result<(), FormatError> {
        match self {
            RefAtom::Num(n) => write!(f, "(num {n})"),
            RefAtom::Sym(t) => write!(f, "(sym {t:?})"),
            RefAtom::Key(t) => write!(f, "(key {t:?})"),
            RefAtom::Exp(u) => write!(f, "(exp {})", join(u.clone().map(|t|format!("{t:?}")), ","))
        }
    }
}
#[derive(Clone, PartialEq)] pub enum ArcAtom {
    Num(usize),
    Sym(Arc<str>),
    Key(Arc<str>),
    Exp(Vec<ArcAtom>),
}
impl ArcAtom {
    pub fn read_all <'a> (source: &'a str) -> impl Iterator<Item = Result<ArcAtom, ParseError>> + 'a {
        TokensIterator::new(source).map(move |result: TokenResult<'a>|match result{
            Err(e) => Err(e),
            Ok(token) => match token.kind {
                Nil => Err(ParseError::Empty),
                Num => match to_number(token.slice_source(source).into()) {
                    Ok(n) => Ok(ArcAtom::Num(n)),
                    Err(e) => return Err(e)
                },
                Sym => Ok(ArcAtom::Sym(token.slice_source(source).into())),
                Key => Ok(ArcAtom::Key(token.slice_source(source).into())),
                Exp => Ok(ArcAtom::Exp({
                    let mut iter = Self::read_all(token.slice_source(source));
                    let mut atoms = vec![];
                    while let Some(atom) = iter.next() {
                        atoms.push(atom?);
                    }
                    atoms
                }))
            },
        })
    }
}
impl<'a> Atom for ArcAtom {
    fn kind (&self) -> TokenKind {
        match self {
            Self::Num(_) => TokenKind::Num,
            Self::Sym(_) => TokenKind::Sym,
            Self::Key(_) => TokenKind::Key,
            Self::Exp(_) => TokenKind::Exp,
        }
    }
    fn text (&self) -> &str {
        match self {
            Self::Num(_)|Self::Exp(_) => "",
            Self::Sym(s) => s.as_ref(),
            Self::Key(k) => k.as_ref(),
        }
    }
    fn num (&self) -> usize {
        match self {
            Self::Num(n) => *n,
            _ => 0
        }
    }
}
impl<'a> Debug for ArcAtom {
    fn fmt (&self, f: &mut Formatter<'_>) -> Result<(), FormatError> {
        match self {
            Self::Num(n) => write!(f, "(num {n})"),
            Self::Sym(t) => write!(f, "(sym {t:?})"),
            Self::Key(t) => write!(f, "(key {t:?})"),
            Self::Exp(u) => write!(f, "(exp {u:?})"),
        }
    }
}
impl<'a> Display for ArcAtom {
    fn fmt (&self, f: &mut Formatter<'_>) -> Result<(), FormatError> {
        match self {
            Self::Num(n) => write!(f, "{n}"),
            Self::Sym(t) => write!(f, "{t}"),
            Self::Key(t) => write!(f, "{t}"),
            Self::Exp(u) => write!(f, "({})", join(u.iter().map(|i|format!("{}", &i)), " "))
        }
    }
}
/// Map EDN tokens to parameters of a given type for a given context
pub trait Context<'a, U>: Sized {
    fn get (&'a self, _atom: &'a impl Atom) -> Option<U> {
        None
    }
    fn get_or_fail (&'a self, atom: &'a impl Atom) -> U {
        self.get(atom).expect("no value")
    }
}
impl<'a, T: Context<'a, U>, U> Context<'a, U> for &T {
    fn get (&'a self, atom: &'a impl Atom) -> Option<U> {
        (*self).get(atom)
    }
    fn get_or_fail (&'a self, atom: &'a impl Atom) -> U {
        (*self).get_or_fail(atom)
    }
}
impl<'a, T: Context<'a, U>, U> Context<'a, U> for Option<T> {
    fn get (&'a self, atom: &'a impl Atom) -> Option<U> {
        self.as_ref().map(|s|s.get(atom)).flatten()
    }
    fn get_or_fail (&'a self, atom: &'a impl Atom) -> U {
        self.as_ref().map(|s|s.get_or_fail(atom)).expect("no provider")
    }
}
/// Implement `Context` for a context and type.
#[macro_export] macro_rules! provide {
    // Provide a value to the EDN template
    ($type:ty:|$self:ident:$State:ty|{ $($pat:pat => $expr:expr),* $(,)? }) => {
        impl<'a> Context<'a, $type> for $State {
            fn get (&'a $self, atom: &'a impl Atom) -> Option<$type> {
                Some(match (atom.kind(), atom.text()) {
                    $((TokenKind::Sym, $pat) => $expr,)*
                    _ => return None
                })
            }
        }
    };
    // Provide a value more generically
    ($lt:lifetime: $type:ty:|$self:ident:$State:ty|{ $($pat:pat => $expr:expr),* $(,)? }) => {
        impl<$lt> Context<$lt, $type> for $State {
            fn get (&$lt $self, atom: &$lt impl Atom) -> Option<$type> {
                Some(match (atom.kind(), atom.text()) {
                    $((TokenKind::Sym, $pat) => $expr,)*
                    _ => return None
                })
            }
        }
    };
}
/// Implement `Context` for a context and numeric type.
///
/// This enables support for numeric literals.
#[macro_export] macro_rules! provide_num {
    // Provide a value that may also be a numeric literal in the EDN, to a generic implementation.
    ($type:ty:|$self:ident:<$T:ident:$Trait:path>|{ $($pat:pat => $expr:expr),* $(,)? }) => {
        impl<'a, $T: $Trait> Context<'a, $type> for $T {
            fn get (&'a $self, atom: &'a impl Atom) -> Option<$type> {
                Some(match (atom.kind(), atom.text()) {
                    $((TokenKind::Sym, $pat) => $expr,)*
                    (TokenKind::Num, _) => atom.num() as $type,
                    _ => return None
                })
            }
        }
    };
    // Provide a value that may also be a numeric literal in the EDN, to a concrete implementation.
    ($type:ty:|$self:ident:$State:ty|{ $($pat:pat => $expr:expr),* $(,)? }) => {
        impl<'a> Context<'a, $type> for $State {
            fn get (&'a $self, atom: &'a impl Atom) -> Option<$type> {
                Some(match (atom.kind(), atom.text()) {
                    $((TokenKind::Sym, $pat) => $expr,)*
                    (TokenKind::Num, _) => atom.num() as $type,
                    _ => return None
                })
            }
        }
    };
}
/// Implement `Context` for a context and content type.
///
/// This enables support for layout expressions.
#[macro_export] macro_rules! provide_content {
    (|$self:ident:$State:ty|{ $($pat:pat => $expr:expr),* $(,)? }) => {
        impl<'a, E: Output> Context<'a, Box<dyn Render<E> + 'a>> for $State {
            fn get (&'a $self, atom: &'a impl Atom) -> Option<Box<dyn Render<E> + 'a>> {
                use RefAtom::*;
                Some(match atom.to_ref() { $(RefAtom::Sym($pat) => $expr),*, _ => return None })
            }
        }
    };
    ($Output:ty: |$self:ident:$State:ty|{ $($pat:pat => $expr:expr),* $(,)? }) => {
        impl<'a> Context<'a, Box<dyn Render<$Output> + 'a>> for $State {
            fn get (&'a $self, atom: &'a impl Atom) -> Option<Box<dyn Render<$Output> + 'a>> {
                use RefAtom::*;
                Some(match atom.to_ref() { $(Sym($pat) => $expr),*, _ => return None })
            }
        }
    }
}
#[macro_export] macro_rules! try_delegate {
    ($s:ident, $atom:expr, $T:ty) => {
        if let [head, tail @ ..] = $atom.as_slice() {
            if let Some(value) = <$T>::try_from_atom($s, head, tail) {
                return Some(value.boxed())
            }
        }
    }
}
pub trait TryFromAtom<'a, T>: Sized {
    fn try_from_atom (state: &'a T, head: &impl Atom, tail: &'a [impl Atom]) ->
        Option<Self>;
}
pub trait TryIntoAtom<'a, T>: Sized {
    fn try_from_atom (state: &'a T, head: &impl Atom, tail: &'a [impl Atom]) ->
        Option<Self>;
}
