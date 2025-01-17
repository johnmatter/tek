#![feature(type_alias_impl_trait)]
#![feature(impl_trait_in_fn_trait_return)]
mod token; pub use self::token::*;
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
        //let content = <dyn ViewContext<::tek_engine::tui::Tui>>::from(&layout);
    }
    Ok(())
}
#[cfg(test)] #[test] fn test_token () -> Result<(), Box<dyn std::error::Error>> {
    use Token::*;
    assert_eq!(Nil, Token::chomp_one("")?);
    assert_eq!(Nil, Token::chomp_one("  \n    \r   \t  ")?);
    assert_eq!(Num("8", 0, 1), Token::chomp_one("8")?);
    assert_eq!(Num("   8     ", 3, 1), Token::chomp_one("   8     ")?);
    assert_eq!(Sym(":foo", 0, 4), Token::chomp_one(":foo")?);
    assert_eq!(Sym("@bar", 0, 4), Token::chomp_one("@bar")?);
    assert_eq!(Key("foo/bar", 0, 7), Token::chomp_one("foo/bar")?);
    Ok(())
}
