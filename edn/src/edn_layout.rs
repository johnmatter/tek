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

pub trait EdnLayout<'a, E: Engine + 'a> where Self: 'a {
    fn get_bool    (&self,    _sym: &str) -> bool { false }
    fn get_unit    (&self,    _sym: &str) -> E::Unit { 0.into() }
    fn get_usize   (&self,    _sym: &str) -> usize { 0 }
    fn get_content (&'a self, _sym: &str) -> Box<EdnRender<'a, E>> { Box::new(()) }
}
