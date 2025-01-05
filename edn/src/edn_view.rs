use crate::*;
use std::marker::PhantomData;
use ::tek_layout::{*, tek_engine::{Usually, Content, Render, RenderBox, Output, Thunk}};
use EdnItem::*;

pub type EdnCallback<'a, Output, State> =
    dyn Fn(&'a State)-> RenderBox<'a, Output> + Send + Sync + 'a;

pub type EdnRenderCallback<'a, Output, State> =
    Box<EdnCallback<'a, Output, State>>;

/// Provides values to the template
pub trait EdnViewData<E: Output> {
    fn get_bool    (&self, _sym: EdnItem<&str>) -> bool { false }
    fn get_unit    (&self, _sym: EdnItem<&str>) -> E::Unit { 0.into() }
    fn get_usize   (&self, _sym: EdnItem<&str>) -> usize { 0 }
    fn get_content <'a> (&'a self, _sym: EdnItem<&'a str>) -> RenderBox<'a, E> { Box::new(()) }
}

/// Renders from EDN source and context.
pub enum EdnView<E: Output, T: EdnViewData<E>> {
    _Unused(PhantomData<E>),
    Ok(T, EdnItem<String>),
    //render: Box<dyn Fn(&'a T)->Box<dyn Render<E> + Send + Sync + 'a> + Send + Sync + 'a>
    Err(String)
}

impl<E: Output, T: EdnViewData<E>> EdnView<E, T> {
    pub fn from_source (state: T, source: &str) -> Self {
        match EdnItem::read_one(&source) {
            Ok((layout, _)) => Self::Ok(state, layout),
            Err(error) => Self::Err(format!("{error}"))
        }
    }
    pub fn from_items (state: T, items: &[EdnItem<&str>]) -> Self {
        Self::Ok(state, EdnItem::Exp(items.iter().map(|i|(*i).clone()).collect()))
    }
}

impl<E: Output, T: EdnViewData<E> + Send + Sync> Content<E> for EdnView<E, T> {
    fn content (&self) -> impl Render<E> {
        use EdnItem::*;
        match self {
            Self::Ok(s, layout) => match layout {
                Nil    => ().boxed(),
                Sym(t) => s.get_content(Sym(t.as_str())).boxed(),
                Key(t) => panic!("todo: add error handling to content() chain. unexpected key {t}"),
                Num(n) => panic!("todo: add error handling to content() chain. unexpected num {n}"),
                Exp(e) => if let [head, tail @ ..] = e.as_slice() {
                    let head = &head.to_ref();
                    match (head, tail) {
                        (Key("align/e"), [a])    => Align::e(s.get_content(a.to_ref())).boxed(),
                        (Key("align/w"), [a])    => Align::w(s.get_content(a.to_ref())).boxed(),
                        (Key("align/x"), [a])    => Align::x(s.get_content(a.to_ref())).boxed(),
                        (Key("bsp/s"),   [a, b]) => Bsp::s(s.get_content(a.to_ref()), s.get_content(b.to_ref()),).boxed(),
                        (Key("bsp/n"),   [a, b]) => Bsp::n(s.get_content(a.to_ref()), s.get_content(b.to_ref()),).boxed(),
                        (Key("bsp/e"),   [a, b]) => Bsp::e(s.get_content(a.to_ref()), s.get_content(b.to_ref()),).boxed(),
                        (Key("fill/x"),  [a])    => Fill::x(s.get_content(a.to_ref())).boxed(),
                        (Key("fill/xy"), [a])    => Fill::xy(s.get_content(a.to_ref())).boxed(),
                        (Key("fixed/x"), [x, a]) => Fixed::x(s.get_unit(x.to_ref()), s.get_content(a.to_ref())).boxed(),
                        (Key("fixed/y"), [y, a]) => Fixed::y(s.get_unit(y.to_ref()), s.get_content(a.to_ref())).boxed(),
                        (Key("push/y"),  [y, a]) => Push::y(s.get_unit(y.to_ref()), s.get_content(a.to_ref())).boxed(),
                        (Key("max/y"),   [y, a]) => Max::y(s.get_unit(y.to_ref()), s.get_content(a.to_ref())).boxed(),
                        (Key("lay"),     args)   => Map(||args.iter(), |a, _|s.get_content(a.to_ref())).boxed(),
                        (Key("row"),     args)   => Map(||args.iter(), |a, _|s.get_content(a.to_ref())).boxed(),
                        (Key("when"),    [c, a]) => When(s.get_bool(c.to_ref()), s.get_content(a.to_ref())).boxed(),
                        _ => todo!("{:?} {:?}", &head, &tail)
                    }
                } else {
                    panic!("todo: add error handling to content() chain. invalid expression {e:?}")
                },
            },
            Self::Err(error) => {
                Box::new(())//&format!("EdnView error: {error:?}"))
            },
            _ => todo!()
        }
        
        //let items = &self.layout;
        //if let (Some(first), rest) = (items.get(0).map(EdnItem::to_str), &items[1..]) {
            //match (first, rest) {
                //("when", [c, a, ..]) => Box::new(move|state|Box::new(
                    //When(state.get_bool(&c.to_ref()), state.get_content(&a.to_ref())))),
                //_ => Box::new(|_|Box::new(()))
            //}
        //} else {
            //Box::new(|_|Box::new(()))
        //}
    }
        //Box::new(match [items.get(0).map(|x|x.to_str()), items[1..]] {
            //["when",     [c, a,    ..]] => When(state.get_bool(c), state.get_content(a)),
            //["either",   [c, a, b, ..]] => Either(state.get_bool(c), state.get_content(a), state.get_content(b)),
            //["fill",     [a,       ..]] => Fill::xy(state.get_content(a)),
            //["fill/x",   [a,       ..]] => Fill::x(state.get_content(a)),
            //["fill/y",   [a,       ..]] => Fill::y(state.get_content(a)),
            //["fixed",    [x, y, a, ..]] => Fixed::xy(state.get_unit(x), state.get_unit(y), state.get_content(a)),
            //["fixed/x",  [x, a,    ..]] => Fixed::x(state.get_unit(x), state.get_content(a)),
            //["fixed/y",  [y, a,    ..]] => Fixed::y(state.get_unit(y), state.get_content(a)),
            //["shrink",   [x, y, a, ..]] => Shrink::xy(state.get_unit(x), state.get_unit(y), state.get_content(a)),
            //["shrink/x", [x, a,    ..]] => Shrink::x(state.get_unit(x), state.get_content(a)),
            //["shrink/y", [y, a,    ..]] => Shrink::y(state.get_unit(y), state.get_content(a)),
            //["expand",   [x, y, a, ..]] => Expand::xy(state.get_unit(x), state.get_unit(y), state.get_content(a)),
            //["expand/x", [x, a,    ..]] => Expand::x(state.get_unit(x), state.get_content(a)),
            //["expand/y", [y, a,    ..]] => Expand::y(state.get_unit(y), state.get_content(a)),
            //["push",     [x, y, a, ..]] => Push::xy(state.get_unit(x), state.get_unit(y), state.get_content(a)),
            //["push/x",   [x, a,    ..]] => Push::x(state.get_unit(x), state.get_content(a)),
            //["push/y",   [y, a,    ..]] => Push::y(state.get_unit(y), state.get_content(a)),
            //["pull",     [x, y, a, ..]] => Pull::xy(state.get_unit(x), state.get_unit(y), state.get_content(a)),
            //["pull/x",   [x, a,    ..]] => Pull::x(state.get_unit(x), state.get_content(a)),
            //["pull/y",   [y, a,    ..]] => Pull::y(state.get_unit(y), state.get_content(a)),
            //_ => Box::
        //})
    //}
}
