use crate::*;
pub type RefAtomResult<'a> = ParseResult<RefAtom<'a>>;
#[derive(Copy, Clone, PartialEq)] pub struct RefAtomIter<'a>(pub TokenIter<'a>);
const_iter!(<'a>|self: RefAtomIter<'a>| => RefAtom<'a> =>
    Some(if let Some(token) = Iterator::next(&mut self.0) {
        token.to_ref_atom(self.0.0).unwrap()
    } else {
        return None
    }));
impl<'a> From<&'a str> for RefAtomIter<'a> {
    fn from (source: &'a str) -> Self { Self::from_source(source) }
}
impl<'a> From<TokenIter<'a>> for RefAtomIter<'a> {
    fn from (iter: TokenIter<'a>) -> Self { Self::from_tokens_iter(iter) }
}
impl<'a> RefAtomIter<'a> {
    pub const fn from_source (source: &'a str) -> Self { Self(TokenIter(source)) }
    pub const fn from_tokens_iter (iter: TokenIter<'a>) -> Self { Self(iter) }
}
#[derive(Copy, Clone, PartialEq)] pub struct RefAtomResultIterator<'a>(pub TokenResultIterator<'a>);
const_iter!(<'a>|self: RefAtomResultIterator<'a>| => RefAtomResult<'a> =>
    Some(if let Some(result) = Iterator::next(&mut self.0) {
        match result { Ok(token) => token.to_ref_atom(self.0.0), Err(e) => Err(e), }
    } else {
        return None
    }));
impl<'a> From<&'a str> for RefAtomResultIterator<'a> {
    fn from (source: &'a str) -> Self { Self::from_source(source) }
}
impl<'a> From<TokenResultIterator<'a>> for RefAtomResultIterator<'a> {
    fn from (iter: TokenResultIterator<'a>) -> Self { Self::from_tokens_iter(iter) }
}
impl<'a> RefAtomResultIterator<'a> {
    pub const fn from_source (source: &'a str) -> Self { Self(TokenResultIterator(source)) }
    pub const fn from_tokens_iter (iter: TokenResultIterator<'a>) -> Self { Self(iter) }
}
#[derive(Copy, Clone, PartialEq)] pub enum RefAtom<'a> {
    Num(usize), Sym(&'a str), Key(&'a str), Exp(RefAtomIter<'a>),
}
impl<'a> RefAtom<'a> {
    pub fn to_arc_atom (&self) -> ArcAtom { todo!() }
    pub fn read_all <'b: 'a> (source: &'b str) -> impl Iterator<Item = ParseResult<RefAtom<'b>>> + 'b {
        TokenResultIterator::new(source).map(move |result|match result {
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
    fn num (&self) -> usize { match self { Self::Num(n) => *n, _ => 0 } }
    fn exp (&self) -> impl Iterator<Item = RefAtom<'a>> {
        match self { Self::Exp(e) => *e, _ => RefAtomIter::from("") }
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
