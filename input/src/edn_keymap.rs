use crate::*;
use EdnItem::*;

pub struct EdnKeyMapToCommand<'a>(Vec<EdnItem<&'a str>>);
impl<'a> EdnKeyMapToCommand<'a> {
    /// Construct keymap from source text or fail
    pub fn new (keymap: &'a str) -> Usually<Self> {
        Ok(Self(EdnItem::<&str>::read_all(keymap)?))
    }
    /// Try to find a binding matching the currently pressed key
    pub fn from <T, C> (&self, state: &T, input: &impl EdnInput) -> Option<C>
    where
        C: Command<T> + EdnCommand<T>
    {
        use EdnItem::*;
        let mut command: Option<C> = None;
        for item in self.0.iter() {
            if let Exp(e) = item {
                match e.as_slice() {
                    [Sym(key), c, args @ ..] if input.matches_edn(key) => {
                        command = C::from_edn(state, c, args);
                        if command.is_some() {
                            break
                        }
                    },
                    _ => {}
                }
            } else {
                panic!("invalid config")
            }
        }
        command
    }
}

pub struct EdnKeymap<'a>(pub Vec<EdnItem<&'a str>>);

impl<'a> EdnKeymap<'a> {
    pub fn command <C, D: Command<C>, E: EdnCommand<C>, I: EdnInput> (
        &self, state: &C, input: &I
    ) -> Option<E> {
        for item in self.0.iter() {
            if let Exp(items) = item {
                match items.as_slice() {
                    [Sym(a), b, c @ ..] => if input.matches_edn(a) {
                        return E::from_edn(state, &b.to_ref(), c)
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

impl<'a> From<&'a str> for EdnKeymap<'a> {
    fn from (source: &'a str) -> Self {
        let items = EdnItem::<&'a str>::read_all(source.as_ref());
        Self(items.expect("failed to load keymap"))
    }
}

#[cfg(test)] #[test] fn test_edn_keymap () {
    let keymap = EdnKeymap::from("");
}
