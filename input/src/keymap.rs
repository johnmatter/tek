use crate::*;
pub trait KeyMap {
    /// Try to find a command that matches the currently pressed key
    fn command <S, C: AtomCommand<S>> (&self, state: &S, input: &impl AtomInput) -> Option<C>;
}
//pub struct SourceKeyMap<'a>(&'a str);
//impl<'a> KeyMap for SourceKeyMap<'a> {
    //fn command <S, C: AtomCommand<S>> (&self, state: &S, input: &impl AtomInput) -> Option<C> {
        //todo!();
        //None
    //}
//}
//pub struct ParsedKeyMap<'a>(TokensIterator<'a>);
//impl<'a> KeyMap for ParsedKeyMap<'a> {
    //fn command <S, C: AtomCommand<S>> (&self, state: &S, input: &impl AtomInput) -> Option<C> {
        //todo!();
        //None
    //}
//}
//pub struct RefKeyMap<'a>(TokensIterator<'a>);
//impl<'a> KeyMap for RefKeyMap<'a> {
    //fn command <S, C: AtomCommand<S>> (&self, state: &S, input: &impl AtomInput) -> Option<C> {
        //todo!();
        ////for token in self.0 {
            ////match token?.kind() {
                ////TokenKind::Exp => match atoms.as_slice() {
                    ////[key, command, args @ ..] => match (key.kind(), key.text()) {
                        ////(TokenKind::Sym, key) => {
                            ////if input.matches_atom(key) {
                                ////let command = C::from_atom(state, command, args);
                                ////if command.is_some() {
                                    ////return command
                                ////}
                            ////}
                        ////},
                        ////_ => panic!("invalid config: {item}")
                    ////},
                    ////_ => panic!("invalid config: {item}")
                ////}
                ////_ => panic!("invalid config: {item}")
            ////}
        ////}
        //None
    //}
//}
pub struct ArcKeyMap(Vec<ArcAtom>);
impl<'a> KeyMap for ArcKeyMap {
    fn command <S, C: AtomCommand<S>> (&self, state: &S, input: &impl AtomInput) -> Option<C> {
        for atom in self.0.iter() {
            match atom {
                ArcAtom::Exp(atoms) => match atoms.as_slice() {
                    [key, command, args @ ..] => match (key.kind(), key.text()) {
                        (TokenKind::Sym, key) => {
                            if input.matches_atom(key) {
                                let command = C::from_atom(state, command, args);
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
pub trait AtomInput: Input {
    fn matches_atom (&self, token: &str) -> bool;
    fn get_event <'a> (_: &impl Atom) -> Option<Self::Event> {
        None
    }
}
/// Turns an EDN item sequence into a command enum variant.
pub trait AtomCommand<C>: Command<C> {
    fn from_atom <'a> (
        state: &C,
        head: &impl Atom,
        tail: &'a [impl Atom]
    ) -> Option<Self>;
}
/** Implement `AtomCommand` for given `State` and `Command` */
#[macro_export] macro_rules! atom_command {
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
        impl<$T: $Trait> AtomCommand<$T> for $Command {
            fn from_atom <'a> (
                $state: &$T, head: &impl Atom, tail: &'a [impl Atom]
            ) -> Option<Self> {
                $(if let (TokenType::Key, $key, [ // if the identifier matches
                    // bind argument ids
                    $($arg),*
                    // bind rest parameters
                    $(, $rest @ ..)?
                ]) = (head.kind(), head.text(), tail) {
                    $(
                        $(let $arg: Option<$type> = Context::<$type>::get($state, $arg);)?
                    )*
                    //$(atom_command!(@bind $state => $arg $(?)? : $type);)*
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
        impl AtomCommand<$State> for $Command {
            fn from_atom <'a> (
                $state: &$State,
                head: &impl Atom,
                tail: &'a [impl Atom],
            ) -> Option<Self> {
                $(if let (TokenType::Key, $key, [ // if the identifier matches
                    // bind argument ids
                    $($arg),*
                    // bind rest parameters
                    $(, $rest @ ..)?
                ]) = (head.kind(), head.text(), tail) {
                    $(
                        $(let $arg: Option<$type> = Context::<$type>::get($state, $arg);)?
                    )*
                    //$(atom_command!(@bind $state => $arg $(?)? : $type);)*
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
#[cfg(test)] #[test] fn test_atom_keymap () -> Usually<()> {
    let keymap = KeyMap::new("")?;
    Ok(())
}
