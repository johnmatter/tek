use crate::*;

/// Configuration
#[derive(Default, Debug)]
pub struct Configuration {
    /// Name of configuration
    pub name: Option<Arc<str>>,
    /// Description of configuration
    pub info: Option<Arc<str>>,
    /// View definition
    pub view: TokenIter<'static>,
    // Input keymap
    pub keys: InputMap<'static, Tek, TekCommand, TuiIn, TokenIter<'static>>
}

impl Configuration {
    pub fn from_file (path: &impl AsRef<Path>, _watch: bool) -> Usually<Self> {
        Self::from_source(String::from_utf8(std::fs::read(path.as_ref())?)?)
    }
    pub fn from_source (source: impl AsRef<str> + 'static) -> Usually<Self> {
        let source: Box<str> = source.as_ref().into();
        let source: &'static str = Box::leak(source);
        let iter = TokenIter::from(source.as_ref());
        let mut name: Option<TokenIter> = None;
        let mut info: Option<TokenIter> = None;
        let mut view: Option<TokenIter> = None;
        let mut keys: Option<TokenIter> = None;
        for token in iter {
            match token.value {
                Value::Exp(_, mut exp) => {
                    let next = exp.next();
                    match next {
                        Some(Token { value: Value::Key(sym), .. }) => match sym {
                            "name" => name = Some(exp),
                            "info" => info = Some(exp),
                            "keys" => keys = Some(exp),
                            "view" => view = Some(exp),
                            _ => return Err(format!("(e3) unexpected symbol {sym:?}").into())
                        },
                        _ => return Err(format!("(e2) unexpected exp {:?}", next.map(|x|x.value)).into())
                    }
                },
                t => return Err(format!("(e1) unexpected token {token:?}").into())
            };
        }
        Ok(Self {
            info: info.and_then(|mut x|x.next()).and_then(|x|if let Value::Str(x) = x.value {
                Some(x.into())
            } else {
                None
            }),
            name: name.and_then(|mut x|x.next()).and_then(|x|if let Value::Str(x) = x.value {
                Some(x.into())
            } else {
                None
            }),
            view: if let Some(view) = view {
                view
            } else {
                return Err(format!("missing view definition").into())
            },
            keys: if let Some(keys) = keys {
                let mut map = InputMap::default();
                // TODO add layers
                map
            } else {
                return Err(format!("missing keys definition").into())
            },
        })
    }
}
