use crate::*;
use std::marker::PhantomData;
use EdnItem::*;
/// Implements `EdnProvide` for content components and expressions
#[macro_export] macro_rules! edn_provide_content {
    (|$self:ident:$Stat:ty|{ $($pat:pat => $expr:expr),* $(,)? }) => {
        impl<'a> EdnProvide<'a, Box<dyn Render<TuiOut> + 'a>> for $State {
            fn get <S: AsRef<str>> (&'a $self, edn: &'a EdnItem<S>) -> Option<Box<dyn Render<TuiOut> + 'a>> {
                Some(match edn.to_ref() {
                    $(EdnItem::Sym($pat) => $expr),*,
                    _ => return None
                })
            }
        }
    }
}
/// Renders from EDN source and context.
#[derive(Default)]
pub enum EdnView<'a, E: Output, T: EdnViewData<'a, E> + std::fmt::Debug> {
    #[default]
    Inert,
    _Unused(PhantomData<&'a E>),
    Ok(T, EdnItem<&'a str>),
    //render: Box<dyn Fn(&'a T)->Box<dyn Render<E> + Send + Sync + 'a> + Send + Sync + 'a>
    Err(String)
}
impl<'a, E: Output, T: EdnViewData<'a, E> + std::fmt::Debug> std::fmt::Debug for EdnView<'a, E, T> {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        match self {
            Self::Inert | Self::_Unused(_) => write!(f, "EdnView::Inert"),
            Self::Ok(state, view) => write!(f, "EdnView::Ok(state={state:?} view={view:?}"),
            Self::Err(error) => write!(f, "EdnView::Err({error})"),
        }
    }
}
impl<'a, E: Output, T> EdnViewData<'a, E> for T where T:
    EdnProvide<'a, bool> +
    EdnProvide<'a, usize> +
    EdnProvide<'a, E::Unit> +
    EdnProvide<'a, Box<dyn Render<E> + 'a>>
{}
impl<'a, E: Output, T: EdnViewData<'a, E> + std::fmt::Debug> EdnView<'a, E, T> {
    pub fn from_source (state: T, source: &'a str) -> Self {
        match EdnItem::read_one(&source) {
            Ok((layout, _)) => Self::Ok(state, layout),
            Err(error) => Self::Err(format!("{error} in {source}"))
        }
    }
    pub fn from_items (state: T, items: Vec<EdnItem<&'a str>>) -> Self {
        Self::Ok(state, EdnItem::Exp(items))
    }
}
impl<E: Output, T: for<'a>EdnViewData<'a, E> + Send + Sync + std::fmt::Debug> Content<E> for EdnView<'_, E, T> {
    fn content (&self) -> impl Render<E> {
        match self {
            Self::Ok(state, layout) => state.get_content(layout),
            Self::Err(_error) => {
                panic!("{self:?}");
                //TODO:&format!("EdnView error: {error:?}")) // FIXME: String is not Render
            },
            _ => todo!()
        }
    }
}
/// Provides values to the template
pub trait EdnViewData<'a, E: Output>:
    EdnProvide<'a, bool> +
    EdnProvide<'a, usize> +
    EdnProvide<'a, E::Unit> +
    EdnProvide<'a, Box<dyn Render<E> + 'a>>
{
    fn get_bool (&'a self, item: &'a EdnItem<&str>) -> bool {
        match &item {
            Num(0) => false,
            Num(_) => true,
            Sym(":true")  | Sym(":t") => true,
            Sym(":false") | Sym(":f") => false,
            _ => EdnProvide::get_or_fail(self, item)
        }
    }
    fn get_usize (&'a self, item: &'a EdnItem<&str>) -> usize {
        match &item { Num(n) => *n, _ => EdnProvide::get_or_fail(self, item) }
    }
    fn get_unit (&'a self, item: &'a EdnItem<&str>) -> E::Unit {
        match &item { Num(n) => (*n as u16).into(), _ => EdnProvide::get_or_fail(self, item) }
    }
    fn get_content (&'a self, item: &'a EdnItem<&'a str>) -> Box<dyn Render<E> + 'a> where E: 'a {
        match item {
            Nil    => Box::new(()),
            Exp(e) => if let [head, tail @ ..] = e.as_slice() {
                if let Some(builtin) = When::<_, RenderBox<'a, E>>::try_from_edn(self, head, tail) {
                    return builtin.boxed()
                }
                if let Some(builtin) = Either::<_, RenderBox<'a, E>, RenderBox<'a, E>>::try_from_edn(
                    self, head, tail
                ) {
                    return builtin.boxed()
                }
                if let Some(builtin) = Align::<_, RenderBox<'a, E>>::try_from_edn(self, head, tail) {
                    return builtin.boxed()
                }
                if let Some(builtin) = Bsp::<_, RenderBox<'a, E>, RenderBox<'a, E>>::try_from_edn(
                    self, head, tail
                ) {
                    return builtin.boxed()
                }
                if let Some(builtin) = Fill::<_, RenderBox<'a, E>>::try_from_edn(self, head, tail) {
                    return builtin.boxed()
                }
                if let Some(builtin) = Fixed::<_, _, RenderBox<'a, E>>::try_from_edn(self, head, tail) {
                    return builtin.boxed()
                }
                if let Some(builtin) = Min::<_, _, RenderBox<'a, E>>::try_from_edn(self, head, tail) {
                    return builtin.boxed()
                }
                if let Some(builtin) = Max::<_, _, RenderBox<'a, E>>::try_from_edn(self, head, tail) {
                    return builtin.boxed()
                }
                if let Some(builtin) = Shrink::<_, _, RenderBox<'a, E>>::try_from_edn(self, head, tail) {
                    return builtin.boxed()
                }
                if let Some(builtin) = Expand::<_, _, RenderBox<'a, E>>::try_from_edn(self, head, tail) {
                    return builtin.boxed()
                }
                if let Some(builtin) = Push::<_, _, RenderBox<'a, E>>::try_from_edn(self, head, tail) {
                    return builtin.boxed()
                }
                if let Some(builtin) = Pull::<_, _, RenderBox<'a, E>>::try_from_edn(self, head, tail) {
                    return builtin.boxed()
                }
                if let Some(builtin) = Margin::<_, _, RenderBox<'a, E>>::try_from_edn(self, head, tail) {
                    return builtin.boxed()
                }
                if let Some(builtin) = Padding::<_, _, RenderBox<'a, E>>::try_from_edn(self, head, tail) {
                    return builtin.boxed()
                }
                EdnProvide::get_or_fail(self, &item)
            } else {
                EdnProvide::get_or_fail(self, &item)
            },
            _ => EdnProvide::get_or_fail(self, &item)
        }
        //panic!("no content")
    }
}
// A function that returns a `RenderBox.
pub type EdnCallback<'a, O, State> =
    dyn Fn(&'a State)-> RenderBox<'a, O> + Send + Sync + 'a;
// A box containing a function that returns a `RenderBox.
pub type EdnRenderCallback<'a, O, State> =
    Box<EdnCallback<'a, O, State>>;
