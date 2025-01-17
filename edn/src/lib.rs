#![feature(type_alias_impl_trait)]
#![feature(impl_trait_in_fn_trait_return)]
mod token;    pub use self::token::*;
mod provide;  pub use self::provide::*;
mod describe; pub use self::describe::*;
pub(crate) use std::fmt::{Debug, Display, Formatter, Error as FormatError};
pub(crate) use std::sync::Arc;
#[cfg(test)] #[test] fn test_lang () -> Result<(), ParseError> {
    use Atom::*;
    assert_eq!(Atom::read_all("")?,
        vec![]);
    assert_eq!(Atom::read_all("  ")?,
        vec![]);
    assert_eq!(Atom::read_all("1234")?,
        vec![Num(1234)]);
    assert_eq!(Atom::read_all("1234 5 67")?,
        vec![Num(1234), Num(5), Num(67)]);
    assert_eq!(Atom::read_all("foo/bar")?,
        vec![Key("foo/bar".into())]);
    assert_eq!(Atom::read_all(":symbol")?,
        vec![Sym(":symbol".into())]);
    assert_eq!(Atom::read_all("      foo/bar :baz       456")?,
        vec![Key("foo/bar".into()), Sym(":baz".into()), Num(456)]);
    assert_eq!(Atom::read_all("    (foo/bar       :baz 456)   ")?,
        vec![Exp(vec![Key("foo/bar".into()), Sym(":baz".into()), Num(456)])]);
    Ok(())
}
#[cfg(test)] #[test] fn test_lang_examples () -> Result<(), ParseError> {
    for example in [
        include_str!("../../tui/examples/edn01.edn"),
        include_str!("../../tui/examples/edn02.edn"),
    ] {
        let items = Atom::read_all(example)?;
        //panic!("{layout:?}");
        //let content = <dyn EdnViewData<::tek_engine::tui::Tui>>::from(&layout);
    }
    Ok(())
}
#[macro_export] macro_rules! from_edn {
    ($($x:tt)*) => {}
}
