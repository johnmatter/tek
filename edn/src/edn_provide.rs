use crate::*;
/// Map EDN tokens to parameters of a given type for a given context
pub trait EdnProvide<'a, U>: Sized {
    fn get (&'a self, _edn: &'a EdnItem<impl AsRef<str>>) -> Option<U> {
        None
    }
    fn get_or_fail (&'a self, edn: &'a EdnItem<impl AsRef<str>>) -> U {
        self.get(edn).expect("no value")
    }
}
impl<'a, T: EdnProvide<'a, U>, U> EdnProvide<'a, U> for &T {
    fn get (&'a self, edn: &'a EdnItem<impl AsRef<str>>) -> Option<U> {
        (*self).get(edn)
    }
    fn get_or_fail (&'a self, edn: &'a EdnItem<impl AsRef<str>>) -> U {
        (*self).get_or_fail(edn)
    }
}
impl<'a, T: EdnProvide<'a, U>, U> EdnProvide<'a, U> for Option<T> {
    fn get (&'a self, edn: &'a EdnItem<impl AsRef<str>>) -> Option<U> {
        self.as_ref().map(|s|s.get(edn)).flatten()
    }
    fn get_or_fail (&'a self, edn: &'a EdnItem<impl AsRef<str>>) -> U {
        self.as_ref().map(|s|s.get_or_fail(edn)).expect("no provider")
    }
}
/// Implement `EdnProvide` for a context and type.
#[macro_export] macro_rules! edn_provide {
    // Provide a value to the EDN template
    ($type:ty:|$self:ident:$State:ty|{ $($pat:pat => $expr:expr),* $(,)? }) => {
        impl<'a> EdnProvide<'a, $type> for $State {
            fn get (&'a $self, edn: &'a EdnItem<impl AsRef<str>>) -> Option<$type> {
                use EdnItem::*;
                Some(match edn.to_ref() { $(Sym($pat) => $expr,)* _ => return None })
            }
        }
    };
    // Provide a value more generically
    ($lt:lifetime: $type:ty:|$self:ident:$State:ty|{ $($pat:pat => $expr:expr),* $(,)? }) => {
        impl<$lt> EdnProvide<$lt, $type> for $State {
            fn get (&$lt $self, edn: &$lt EdnItem<impl AsRef<str>>) -> Option<$type> {
                use EdnItem::*;
                Some(match edn.to_ref() { $(Sym($pat) => $expr,)* _ => return None })
            }
        }
    };
}
/// Implement `EdnProvide` for a context and numeric type.
///
/// This enables support for numeric literals.
#[macro_export] macro_rules! edn_provide_num {
    // Provide a value that may also be a numeric literal in the EDN, to a generic implementation.
    ($type:ty:|$self:ident:<$T:ident:$Trait:path>|{ $($pat:pat => $expr:expr),* $(,)? }) => {
        impl<'a, $T: $Trait> EdnProvide<'a, $type> for $T {
            fn get (&'a $self, edn: &'a EdnItem<impl AsRef<str>>) -> Option<$type> {
                use EdnItem::*;
                Some(match edn.to_ref() { $(Sym($pat) => $expr,)* Num(n) => n as $type, _ => return None })
            }
        }
    };
    // Provide a value that may also be a numeric literal in the EDN, to a concrete implementation.
    ($type:ty:|$self:ident:$State:ty|{ $($pat:pat => $expr:expr),* $(,)? }) => {
        impl<'a> EdnProvide<'a, $type> for $State {
            fn get (&'a $self, edn: &'a EdnItem<impl AsRef<str>>) -> Option<$type> {
                use EdnItem::*;
                Some(match edn.to_ref() { $(Sym($pat) => $expr,)* Num(n) => n as $type, _ => return None })
            }
        }
    };
}
/// Implement `EdnProvide` for a context and content type.
///
/// This enables support for layout expressions.
#[macro_export] macro_rules! edn_provide_content {
    (|$self:ident:$State:ty|{ $($pat:pat => $expr:expr),* $(,)? }) => {
        impl<'a, E: Output> EdnProvide<'a, Box<dyn Render<E> + 'a>> for $State {
            fn get (&'a $self, edn: &'a EdnItem<impl AsRef<str>>) -> Option<Box<dyn Render<E> + 'a>> {
                Some(match edn.to_ref() {
                    $(EdnItem::Sym($pat) => $expr),*,
                    _ => return None
                })
            }
        }
    };
    ($Output:ty: |$self:ident:$State:ty|{ $($pat:pat => $expr:expr),* $(,)? }) => {
        impl<'a> EdnProvide<'a, Box<dyn Render<$Output> + 'a>> for $State {
            fn get (&'a $self, edn: &'a EdnItem<impl AsRef<str>>) -> Option<Box<dyn Render<$Output> + 'a>> {
                Some(match edn.to_ref() {
                    $(EdnItem::Sym($pat) => $expr),*,
                    _ => return None
                })
            }
        }
    }
}
