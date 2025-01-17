use crate::*;
pub trait KeyMap {
    /// Try to find a command that matches the currently pressed key
    fn command <S, C: EdnCommand<S>> (&self, state: &S, input: &impl EdnInput) -> Option<C>;
}
pub struct SourceKeyMap<'a>(&'a str);
impl<'a> KeyMap for SourceKeyMap<'a> {
    fn command <S, C: EdnCommand<S>> (&self, state: &S, input: &impl EdnInput) -> Option<C> {
        todo!();
        None
    }
}
pub struct ParsedKeyMap<'a>(TokenIterator<'a>);
impl<'a> KeyMap for ParsedKeyMap<'a> {
    fn command <S, C: EdnCommand<S>> (&self, state: &S, input: &impl EdnInput) -> Option<C> {
        todo!();
        None
    }
}
pub struct RefKeyMap<'a>(TokenIterator<'a>);
impl<'a> KeyMap for RefKeyMap<'a> {
    fn command <S, C: EdnCommand<S>> (&self, state: &S, input: &impl EdnInput) -> Option<C> {
        todo!();
        //for token in self.0 {
            //match token?.kind() {
                //TokenKind::Exp => match atoms.as_slice() {
                    //[key, command, args @ ..] => match (key.kind(), key.text()) {
                        //(TokenKind::Sym, key) => {
                            //if input.matches_edn(key) {
                                //let command = C::from_edn(state, command, args);
                                //if command.is_some() {
                                    //return command
                                //}
                            //}
                        //},
                        //_ => panic!("invalid config: {item}")
                    //},
                    //_ => panic!("invalid config: {item}")
                //}
                //_ => panic!("invalid config: {item}")
            //}
        //}
        None
    }
}
pub struct ArcKeyMap(Vec<ArcAtom>);
impl<'a> KeyMap for ArcKeyMap {
    fn command <S, C: EdnCommand<S>> (&self, state: &S, input: &impl EdnInput) -> Option<C> {
        for atom in self.0.iter() {
            match atom {
                ArcAtom::Exp(atoms) => match atoms.as_slice() {
                    [key, command, args @ ..] => match (key.kind(), key.text()) {
                        (TokenKind::Sym, key) => {
                            if input.matches_edn(key) {
                                let command = C::from_edn(state, command, args);
                                if command.is_some() {
                                    return command
                                }
                            }
                        },
                        _ => panic!("invalid config: {atom}")
                    },
                    _ => panic!("invalid config: {atom}")
                }
                _ => panic!("invalid config: {atom}")
            }
        }
        None
    }
}
/// [Input] state that can be matched against an [Atom].
pub trait EdnInput: Input {
    fn matches_edn (&self, token: &str) -> bool;
    fn get_event <'a> (_: &impl Atom<'a>) -> Option<Self::Event> {
        None
    }
}
/// Turns an EDN item sequence into a command enum variant.
pub trait EdnCommand<C>: Command<C> {
    fn from_edn <'a> (
        state: &C,
        head: &impl Atom<'a>,
        tail: &'a [impl Atom<'a>]
    ) -> Option<Self>;
}
/** Implement `EdnCommand` for given `State` and `Command` */
#[macro_export] macro_rules! edn_command {
    ($Command:ty : |$state:ident:<$T:ident: $Trait:path>| { $((
        // identifier
        $key:literal [
            // named parameters
            $(
                // argument name
                $arg:ident
                // if type is not provided defaults to Atom
                $(
                    // type:name separator
                    :
                    // argument type
                    $type:ty
                )?
            ),*
            // rest of parameters
            $(, ..$rest:ident)?
        ]
        // bound command:
        $command:expr
    ))* }) => {
        impl<$T: $Trait> EdnCommand<$T> for $Command {
            fn from_edn <'a> (
                $state: &$T,
                head: &impl Atom,
                tail: &'a [impl Atom]
            ) -> Option<Self> {
                $(if let (Atom::Key($key), [ // if the identifier matches
                    // bind argument ids
                    $($arg),*
                    // bind rest parameters
                    $(, $rest @ ..)?
                ]) = (head.to_ref(), tail) {
                    $(
                        $(let $arg: Option<$type> = Context::<$type>::get($state, $arg);)?
                    )*
                    //$(edn_command!(@bind $state => $arg $(?)? : $type);)*
                    return Some($command)
                })*
                None
            }
        }
    };
    ($Command:ty : |$state:ident:$State:ty| { $((
        // identifier
        $key:literal [
            // named parameters
            $(
                // argument name
                $arg:ident
                // if type is not provided defaults to Atom
                $(
                    // type:name separator
                    :
                    // argument type
                    $type:ty
                )?
            ),*
            // rest of parameters
            $(, ..$rest:ident)?
        ]
        // bound command:
        $command:expr
    ))* }) => {
        impl EdnCommand<$State> for $Command {
            fn from_edn <'a> (
                $state: &$State,
                head: &impl Atom,
                tail: &'a [impl Atom],
            ) -> Option<Self> {
                $(if let (Atom::Key($key), [ // if the identifier matches
                    // bind argument ids
                    $($arg),*
                    // bind rest parameters
                    $(, $rest @ ..)?
                ]) = (head.to_ref(), tail) {
                    $(
                        $(let $arg: Option<$type> = Context::<$type>::get($state, $arg);)?
                    )*
                    //$(edn_command!(@bind $state => $arg $(?)? : $type);)*
                    return Some($command)
                })*
                None
            }
        }
    };
    (@bind $state:ident =>$arg:ident ? : $type:ty) => {
        let $arg: Option<$type> = Context::<$type>::get($state, $arg);
    };
    (@bind $state:ident => $arg:ident : $type:ty) => {
        let $arg: $type = Context::<$type>::get_or_fail($state, $arg);
    };
}
#[cfg(test)] #[test] fn test_edn_keymap () -> Usually<()> {
    let keymap = KeyMap::new("")?;
    Ok(())
}
