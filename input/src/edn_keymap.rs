use crate::*;
use EdnItem::*;

pub struct EdnKeymap(pub Vec<EdnItem<String>>);

impl EdnKeymap {
    pub fn command <C, D: Command<C>, E: EdnCommand<C>, I: EdnInput> (
        &self, state: &C, input: &I
    ) -> Option<E> {
        for item in self.0.iter() {
            if let Exp(items) = item {
                match items.as_slice() {
                    [Sym(a), b, c @ ..] => if input.matches(a.as_str()) {
                        return Some(E::from_edn(state, &b.to_ref(), c))
                    },
                    _ => unreachable!()
                }
            } else {
                unreachable!()
            }
        }
        None
    }
}

impl<T: AsRef<str>> From<T> for EdnKeymap {
    fn from (source: T) -> Self {
        Self(EdnItem::<String>::read_all(source.as_ref()).expect("failed to load keymap"))
    }
}

#[cfg(test)] #[test] fn test_edn_keymap () {
    let keymap = EdnKeymap::from("");
}
