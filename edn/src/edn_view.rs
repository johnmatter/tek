use crate::*;
use std::marker::PhantomData;
use ::tek_layout::{*, tek_engine::{Usually, Content, Render, RenderBox, Engine, Thunk}};
use EdnItem::*;

pub type EdnCallback<'a, Engine, State> =
    dyn Fn(&'a State)-> RenderBox<'a, Engine> + Send + Sync + 'a;

pub type EdnRenderCallback<'a, Engine, State> =
    Box<EdnCallback<'a, Engine, State>>;

pub trait EdnViewData<E: Engine> {
    fn get_bool    (&self,    _sym: &str) -> bool { false }
    fn get_unit    (&self,    _sym: &str) -> E::Unit { 0.into() }
    fn get_usize   (&self,    _sym: &str) -> usize { 0 }
    fn get_content <'a> (&'a self, _sym: &'a str) -> RenderBox<'a, E> { Box::new(()) }
}

/// Renders from EDN source and context.
pub struct EdnView<E: Engine, T: EdnViewData<E>> {
    _engine: PhantomData<E>,
    context: T,
    layout:  EdnItem<String>
    //render: Box<dyn Fn(&'a T)->Box<dyn Render<E> + Send + Sync + 'a> + Send + Sync + 'a>
}

impl<E: Engine, T: EdnViewData<E>> EdnView<E, T> {
    pub fn new (context: T, source: &str) -> Usually<Self> {
        let layout = EdnItem::read_one(&source)?.0;
        Ok(Self { _engine: Default::default(), context, layout, })
    }
}

impl<E: Engine, T: EdnViewData<E> + Send + Sync> Content<E> for EdnView<E, T> {
    fn content (&self) -> impl Render<E> {
        use EdnItem::*;
        match &self.layout {
            Nil    => ().boxed(),
            Sym(t) => self.context.get_content(t.as_str()).boxed(),
            Key(t) => panic!("todo: add error handling to content() chain. unexpected key {t}"),
            Num(n) => panic!("todo: add error handling to content() chain. unexpected num {n}"),
            Exp(e) => if let [head, tail @ ..] = e.as_slice() {
                let head = &head.to_ref();
                match (head, tail) {
                    (Key("when"), [Sym(c), Sym(a)]) => When(
                        self.context.get_bool(c.as_str()),
                        self.context.get_content(a.as_str())).boxed(),
                    (Key("bsp/s"), [Sym(a), Sym(b)]) => Bsp::s(
                        self.context.get_content(a.as_str()),
                        self.context.get_content(b.as_str())).boxed(),
                    _ => todo!("{:?} {:?}", &head, &tail)
                }
            } else {
                panic!("todo: add error handling to content() chain. invalid expression {e:?}")
            },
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
