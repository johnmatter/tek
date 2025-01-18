use crate::*;
use std::{sync::Arc, marker::PhantomData};
use TokenKind::*;
/// Define an EDN-backed view.
///
/// This consists of:
/// * render callback (implementation of [Content])
/// * value providers (implementations of [Context])
#[macro_export] macro_rules! view {
    ($Output:ty: |$self:ident: $App:ty| $content:expr; {
        $( $type:ty { $($sym:literal => $value:expr),* } );*
    }) => {
        impl Content<$Output> for $App {
            fn content(&$self) -> impl Render<$Output> { $content }
        }
        $(
            impl<'a> Context<'a, $type> for $App {
                fn get (&'a $self, atom: &'a impl Atom) -> Option<$type> {
                    Some(match atom.to_ref() { $(Atom::Sym($sym) => $value,)* _ => return None })
                }
            }
        )*
    }
}
/// Implements `Context` for content components and expressions
#[macro_export] macro_rules! provide_content {
    (|$self:ident:$State:ty|{ $($pat:pat => $expr:expr),* $(,)? }) => {
        impl<'a, E: Output> Context<'a, Box<dyn Render<E> + 'a>> for $State {
            fn get (&'a $self, atom: &'a impl Atom) -> Option<Box<dyn Render<E> + 'a>> {
                Some(match atom.to_ref() {
                    $(Atom::Sym($pat) => $expr),*,
                    _ => return None
                })
            }
        }
    };
    ($Output:ty: |$self:ident:$State:ty|{ $($pat:pat => $expr:expr),* $(,)? }) => {
        impl<'a> Context<'a, Box<dyn Render<$Output> + 'a>> for $State {
            fn get (&'a $self, atom: &'a impl Atom) -> Option<Box<dyn Render<$Output> + 'a>> {
                Some(match atom.to_ref() {
                    $(Atom::Sym($pat) => $expr),*,
                    _ => return None
                })
            }
        }
    }
}
/// Renders from EDN source and context.
#[derive(Default)] pub enum AtomView<'a, E: Output, T: ViewContext<'a, E> + std::fmt::Debug> {
    #[default] Inert,
    Ok(T, Atom<Arc<str>>),
    //render: Box<dyn Fn(&'a T)->Box<dyn Render<E> + Send + Sync + 'a> + Send + Sync + 'a>
    Err(String),
    _Unused(PhantomData<&'a E>),
}
impl<'a, E: Output, T: ViewContext<'a, E> + std::fmt::Debug> std::fmt::Debug for AtomView<'a, E, T> {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        match self {
            Self::Inert | Self::_Unused(_) =>
                write!(f, "AtomView::Inert"),
            Self::Ok(state, view) =>
                write!(f, "AtomView::Ok(state={state:?} view={view:?}"),
            Self::Err(error) =>
                write!(f, "AtomView::Err({error})"),
            _ => unreachable!()
        }
    }
}
impl<'a, E: Output, T> ViewContext<'a, E> for T where T:
    Context<'a, bool> +
    Context<'a, usize> +
    Context<'a, E::Unit> +
    Context<'a, Box<dyn Render<E> + 'a>>
{}
impl<'a, E: Output, T: ViewContext<'a, E> + std::fmt::Debug> AtomView<'a, E, T> {
    pub fn from_source (state: T, source: &'a str) -> Self {
        match RefAtom::read_one(&source) {
            Ok((layout, _)) => Self::Ok(state, layout),
            Err(error) => Self::Err(format!("{error} in {source}"))
        }
    }
    pub fn from_atoms (state: T, atoms: Vec<impl Atom>) -> Self {
        Self::Ok(state, Atom::Exp(atoms).to_arc())
    }
}
impl<E: Output, T: for<'a>ViewContext<'a, E> + Send + Sync + std::fmt::Debug> Content<E> for AtomView<'_, E, T> {
    fn content (&self) -> impl Render<E> {
        match self {
            Self::Ok(state, layout) => state.get_content(layout),
            Self::Err(_error) => {
                panic!("{self:?}");
                //TODO:&format!("AtomView error: {error:?}")) // FIXME: String is not Render
            },
            _ => todo!()
        }
    }
}
/// Provides values to the template
pub trait ViewContext<'a, E: Output>:
    Context<'a, bool> +
    Context<'a, usize> +
    Context<'a, E::Unit> +
    Context<'a, Box<dyn Render<E> + 'a>>
{
    fn get_bool (&'a self, atom: RefAtom<'a>) -> Option<bool> {
        Some(match atom.kind() {
            Sym => match atom.text().as_ref() {
                ":false" | ":f" => false,
                ":true"  | ":t" => true,
                _ => return Context::get(self, atom)
            },
            Num => match atom.num() {
                0 => false,
                _ => true
            },
            _ => return Context::get(self, atom)
        })
    }
    fn get_usize (&'a self, atom: RefAtom<'a>) -> Option<usize> {
        Some(match atom.kind() {
            Num => atom.num(),
            _ => return Context::get(self, atom) 
        })
    }
    fn get_unit (&'a self, atom: RefAtom<'a>) -> Option<E::Unit> {
        Some(match atom.kind() {
            Num => E::Unit::from(atom.num() as u16),
            _ => return Context::get(self, atom) 
        })
    }
    fn get_content (&'a self, atom: RefAtom<'a>) -> Option<Box<dyn Render<E> + 'a>> where E: 'a {
        try_delegate!(self, atom, When::<_, RenderBox<'a, E>>);
        try_delegate!(self, atom, Either::<_, RenderBox<'a, E>, RenderBox<'a, E>>);
        try_delegate!(self, atom, Align::<_, RenderBox<'a, E>>);
        try_delegate!(self, atom, Bsp::<_, RenderBox<'a, E>, RenderBox<'a, E>>);
        try_delegate!(self, atom, Fill::<_, RenderBox<'a, E>>);
        try_delegate!(self, atom, Fixed::<_, _, RenderBox<'a, E>>);
        try_delegate!(self, atom, Min::<_, _, RenderBox<'a, E>>);
        try_delegate!(self, atom, Max::<_, _, RenderBox<'a, E>>);
        try_delegate!(self, atom, Shrink::<_, _, RenderBox<'a, E>>);
        try_delegate!(self, atom, Expand::<_, _, RenderBox<'a, E>>);
        try_delegate!(self, atom, Push::<_, _, RenderBox<'a, E>>);
        try_delegate!(self, atom, Pull::<_, _, RenderBox<'a, E>>);
        try_delegate!(self, atom, Margin::<_, _, RenderBox<'a, E>>);
        try_delegate!(self, atom, Padding::<_, _, RenderBox<'a, E>>);
        Context::get_or_fail(self, atom)
    }
}
// A function that returns a `RenderBox.
pub type AtomCallback<'a, O, State> =
    dyn Fn(&'a State)-> RenderBox<'a, O> + Send + Sync + 'a;
// A box containing a function that returns a `RenderBox.
pub type AtomRenderCallback<'a, O, State> =
    Box<AtomCallback<'a, O, State>>;

pub trait TryFromAtom<'a, T>: Sized {
    fn try_from_atoms (state: &'a T, atoms: impl Iterator<Item = RefAtom<'a>> + 'a) -> Option<Self>;
}
pub trait TryIntoAtom<'a, T>: Sized {
    fn try_into_atoms (&self) -> Option<RefAtomsIterator<'a>>;
}
#[macro_export] macro_rules! try_from_atoms {
    (<$l:lifetime, $E:ident>: $Struct:ty: |$state:ident,$atoms:ident|$body:expr) => {
        impl<$l, $E: Output + $l, T: ViewContext<$l, $E>> TryFromAtom<$l, T> for $Struct {
            fn try_from_atoms ($state: &$l T, mut $atoms: impl Iterator<Item = RefAtom<$l>> + $l) -> Option<Self> {
                $body;
                None
            }
        }
    }
}
