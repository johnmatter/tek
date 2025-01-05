use crate::*;
use std::marker::PhantomData;
use ::tek_layout::{*, tek_engine::{Usually, Content, Render, Engine, Thunk}};
use EdnItem::*;

/// Compiles view from EDN form to Thunk
pub struct EdnView<'a, E: Engine + 'a, T: EdnLayout<'a, E> + 'a>(
    PhantomData<&'a (E, T)>,
    EdnItem<String>,
    //Box<dyn Fn(&'a T)->Box<dyn Render<E> + Send + Sync + 'a> + Send + Sync + 'a>
);

impl<'a, E: Engine + 'a, T: EdnLayout<'a, E> + 'a> EdnView<'a, E, T> {
    pub fn new (source: &'a str) -> Usually<Self> {
        let (item, _): (EdnItem<String>, _) = EdnItem::read_one(&source)?;
        Ok(Self(Default::default(), item))
    }
}

pub type EdnRender<'a, Engine> =
    dyn Render<Engine> + Send + Sync + 'a;

pub type EdnCallback<'a, Engine, State> =
    dyn Fn(&'a State)->Box<EdnRender<'a, Engine>> + Send + Sync + 'a;

pub type EdnRenderCallback<'a, Engine, State> =
    Box<EdnCallback<'a, Engine, State>>;

pub trait EdnLayout<'a, E: Engine + 'a> where Self: 'a {
    fn get_bool    (&self, _: &EdnItem<&str>) -> bool { false }
    fn get_unit    (&self, _: &EdnItem<&str>) -> E::Unit { 0.into() }
    fn get_usize   (&self, _: &EdnItem<&str>) -> usize { 0 }
    fn get_content (&'a self, _: &EdnItem<&str>) -> Box<EdnRender<'a, E>> { Box::new(()) }
    fn parse (items: &'a [EdnItem<String>]) -> EdnRenderCallback<'a, E, Self> {
        if let (Some(first), rest) = (items.get(0).map(EdnItem::to_str), &items[1..]) {
            match (first, rest) {
                ("when", [c, a, ..]) => Box::new(move|state|Box::new(
                    When(state.get_bool(&c.to_ref()), state.get_content(&a.to_ref())))),
                _ => Box::new(|_|Box::new(()))
            }
        } else {
            Box::new(|_|Box::new(()))
        }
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
