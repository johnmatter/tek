use crate::*;
use std::marker::PhantomData;
use ::tek_layout::{*, tek_engine::{Usually, Content, Render, Engine, Thunk}};
use EdnItem::*;

pub type EdnRender<'a, Engine> =
    dyn Render<Engine> + Send + Sync + 'a;

pub type EdnCallback<'a, Engine, State> =
    dyn Fn(&'a State)->Box<EdnRender<'a, Engine>> + Send + Sync + 'a;

pub type EdnRenderCallback<'a, Engine, State> =
    Box<EdnCallback<'a, Engine, State>>;

pub trait EdnLayout<E: Engine> {
    fn get_bool    (&self,    _sym: &str) -> bool { false }
    fn get_unit    (&self,    _sym: &str) -> E::Unit { 0.into() }
    fn get_usize   (&self,    _sym: &str) -> usize { 0 }
    fn get_content <'a> (&'a self, _sym: &'a str) -> Box<EdnRender<'a, E>> { Box::new(()) }
}

/// Renders from EDN source and context.
pub struct EdnView<E: Engine, T: EdnLayout<E>> {
    _engine: PhantomData<E>,
    context: T,
    layout:  EdnItem<String>
    //render: Box<dyn Fn(&'a T)->Box<dyn Render<E> + Send + Sync + 'a> + Send + Sync + 'a>
}

impl<E: Engine, T: EdnLayout<E>> EdnView<E, T> {
    pub fn new (context: T, source: &str) -> Usually<Self> {
        let layout = EdnItem::read_one(&source)?.0;
        Ok(Self { _engine: Default::default(), context, layout, })
    }
}

impl<E: Engine, T: EdnLayout<E> + Send + Sync> Content<E> for EdnView<E, T> {
    fn content (&self) -> impl Render<E> {
        use EdnItem::*;
        match &self.layout {
            Nil    => None,
            Sym(t) => Some(self.context.get_content(t.as_str())),
            Key(t) => panic!("todo: add error handling to content() chain. unexpected key {t}"),
            Num(n) => panic!("todo: add error handling to content() chain. unexpected num {n}"),
            Exp(e) => todo!("exp {e:?}"),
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
