use crate::*;
#[derive(Debug, Copy, Clone, Default, PartialEq)] pub enum AtomType {
    #[default] Nil, Num, Sym, Key, Exp
}
pub trait Atom: Sized + Send + Sync {
    fn kind (&self) -> TokenKind;
    fn text (&self) -> &str;
    fn num (&self) -> usize;
    fn exp (&self) -> impl Iterator<Item = Self>;
}
