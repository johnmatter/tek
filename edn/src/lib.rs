#![feature(adt_const_params)]
#![feature(type_alias_impl_trait)]
#![feature(impl_trait_in_fn_trait_return)]
mod error;   pub use self::error::*;
mod token;   pub use self::token::*;
mod iter;    pub use self::iter::*;
mod context; pub use self::context::*;
//mod atom;     pub use self::atom::*;
//mod atom_ref; pub use self::atom_ref::*;
//mod atom_arc; pub use self::atom_arc::*;
pub(crate) use self::Value::*;
pub(crate) use self::ParseError::*;
//pub(crate) use self::TokenKind::*;
pub(crate) use std::sync::Arc;
//pub(crate) use std::marker::ConstParamTy;
pub(crate) use itertools::join;
pub(crate) use konst::iter::{ConstIntoIter, IsIteratorKind};
pub(crate) use konst::string::{split_at, str_range, char_indices};
pub(crate) use std::error::Error;
pub(crate) use std::fmt::{Debug, Display, Formatter, Result as FormatResult, Error as FormatError};
/// Static iteration helper.
#[macro_export] macro_rules! iterate {
    ($expr:expr => $arg: pat => $body:expr) => {
        let mut iter = $expr;
        while let Some(($arg, next)) = iter.next() {
            $body;
            iter = next;
        }
    }
}
/// Implement the const iterator pattern.
#[macro_export] macro_rules! const_iter {
    ($(<$l:lifetime>)?|$self:ident: $Struct:ty| => $Item:ty => $expr:expr) => {
        impl$(<$l>)? Iterator for $Struct {
            type Item = $Item;
            fn next (&mut $self) -> Option<$Item> { $expr }
        }
        impl$(<$l>)? ConstIntoIter for $Struct {
            type Kind = IsIteratorKind;
            type Item = $Item;
            type IntoIter = Self;
        }
    }
}
#[cfg(test)] #[test] fn test_token () -> Result<(), Box<dyn std::error::Error>> {
    let source = ":f00";
    let mut token = Token { source, start: 0, length: 1, value: Sym(":") };
    token = token.grow_sym();
    assert_eq!(token, Token { source, start: 0, length: 2, value: Sym(":f") }); 
    token = token.grow_sym();
    assert_eq!(token, Token { source, start: 0, length: 3, value: Sym(":f0") }); 
    token = token.grow_sym();
    assert_eq!(token, Token { source, start: 0, length: 4, value: Sym(":f00") }); 

    let src = "";
    assert_eq!(None, SourceIter(src).next());

    let src = "  \n    \r   \t  ";
    assert_eq!(None, SourceIter(src).next());

    let src = "7";
    assert_eq!(Num(7), SourceIter(src).next().unwrap().0.value);

    let src = "     100         ";
    assert_eq!(Num(100), SourceIter(src).next().unwrap().0.value);

    let src = "     9a         ";
    assert_eq!(Err(Unexpected('a')), SourceIter(src).next().unwrap().0.value);

    let src = "     :123foo      ";
    assert_eq!(Sym(":123foo"), SourceIter(src).next().unwrap().0.value);

    let src = " \r\r\r\n\n\n@bar456\t\t\t\t\t\t";
    assert_eq!(Sym("@bar456"), SourceIter(src).next().unwrap().0.value);

    let src = "foo123";
    assert_eq!(Key("foo123"), SourceIter(src).next().unwrap().0.value);

    let src = "foo/bar";
    assert_eq!(Key("foo/bar"), SourceIter(src).next().unwrap().0.value);

    Ok(())
}
#[cfg(test)] #[test] fn test_examples () -> Result<(), ParseError> {    
    let src = include_str!("../../tek/src/view_arranger.edn");
    let mut view = SourceIter(src);
    assert_eq!(view.0, src);
    let mut expr = view.peek();
    assert_eq!(view.0, src);
    assert_eq!(expr, Some(Token {
        source: src,
        start:  0,
        length: src.len(),
        value:  Exp(0, SourceIter(&src[1..]))
    }));
    //panic!("{view:?}");
    //panic!("{:#?}", expr);
    //for example in [
        //include_str!("../../tui/examples/edn01.edn"),
        //include_str!("../../tui/examples/edn02.edn"),
    //] {
        ////let items = Atom::read_all(example)?;
        ////panic!("{layout:?}");
        ////let content = <dyn ViewContext<::tek_engine::tui::Tui>>::from(&layout);
    //}
    Ok(())
}
