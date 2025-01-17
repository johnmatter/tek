use crate::*;
use std::sync::Arc;
pub enum EdnIterator {
    Nil,
    Sym(Arc<str>),
    Exp(Vec<EdnIterator>)
}
impl EdnIterator {
    pub fn new (item: &EdnItem) -> Self {
        use EdnItem::*;
        match item {
            Sym(t) => Self::Sym(t.clone()),
            Exp(i) => Self::Exp(i.iter().map(EdnIterator::new).collect()),
            _ => Self::Nil,
        }
    }
}
impl Iterator for EdnIterator {
    type Item = EdnItem;
    fn next (&mut self) -> Option<Self::Item> {
        use EdnIterator::*;
        match self {
            Sym(t) => {
                let t = *t;
                *self = Nil;
                Some(Sym(t))
            },
            Exp(v) => match v.as_mut_slice() {
                [a] => if let Some(next) = a.next() {
                    Some(next)
                } else {
                    *self = Exp(v.split_off(1));
                    self.next()
                },
                _ => {
                    *self = Nil;
                    None
                }
            },
            _ => {
                *self = Nil;
                None
            }
        }
    }
}
