use crate::*;
pub type ArcAtomResult = ParseResult<ArcAtom>;
//const_iter!(|self: ArcAtomIter| => ArcAtom =>
    //Some(if let Some(token) = Iterator::next(&mut self.0) {
        //token.to_arc_atom(self.0.0).unwrap()
    //} else {
        //return None
    //}));
#[derive(Clone, PartialEq)] pub enum ArcAtom {
    Num(usize),
    Sym(Arc<str>),
    Key(Arc<str>),
    Exp(Vec<ArcAtom>),
}
impl ArcAtom {
    pub fn read_all <'a> (source: &'a str) -> impl Iterator<Item = Result<ArcAtom, ParseError>> + 'a {
        TokenResultIterator::new(source).map(move |result: TokenResult<'a>|match result{
            Err(e) => Err(e),
            Ok(token) => match token.kind() {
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

impl Atom for ArcAtom {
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
    fn exp (&self) -> impl Iterator<Item = ArcAtom> {
        let cheap_clone = |t: &ArcAtom|t.clone();
        if let Self::Exp(e) = self {
            return e.iter().map(cheap_clone)
        } else {
            let empty: &[ArcAtom] = &[];
            empty.iter().map(cheap_clone)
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
