#![allow(unused)]
#![allow(clippy::unit_arg)]
#![feature(adt_const_params)]
#![feature(type_alias_impl_trait)]
#![feature(impl_trait_in_assoc_type)]
#![feature(associated_type_defaults)]

/// Standard result type.
pub type Usually<T> = std::result::Result<T, Box<dyn Error>>;
/// Standard optional result type.
pub type Perhaps<T> = std::result::Result<Option<T>, Box<dyn Error>>;

pub mod model;   pub use self::model::*;
pub mod view;    pub use self::view::*;
pub mod control; pub use self::control::*;
pub mod audio;   pub use self::audio::*;

pub mod arranger;  pub use self::arranger::*;
pub mod groovebox; pub use self::groovebox::*;
pub mod mixer;     pub use self::mixer::*;
pub mod pool;      pub use self::pool::*;
pub mod sequencer; pub use self::sequencer::*;

pub use ::tek_time; pub use ::tek_time::*;
pub use ::tek_jack; pub use ::tek_jack::{*, jack::{*, contrib::*}};
pub use ::tek_midi; pub use ::tek_midi::{*, midly::{*, num::*, live::*}};
pub use ::tek_sampler::{self, *};
pub use ::tek_plugin::{self, *};
pub use ::tek_tui::{
    *,
    tek_edn::*,
    tek_input::*,
    tek_output::*,
    crossterm::{
        self,
        event::{
            Event, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers,
            KeyCode::{self, *},
        }
    },
    ratatui::{
        self,
        prelude::{Color, Style, Stylize, Buffer, Modifier},
        buffer::Cell,
    }
};

pub(crate) use std::cmp::{Ord, Eq, PartialEq};
pub(crate) use std::collections::BTreeMap;
pub(crate) use std::error::Error;
pub(crate) use std::fmt::{Debug, Display, Formatter};
pub(crate) use std::io::{Stdout, stdout};
pub(crate) use std::marker::PhantomData;
pub(crate) use std::ops::{Add, Sub, Mul, Div, Rem};
pub(crate) use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::{self, *}};
pub(crate) use std::sync::{Arc, Mutex, RwLock};
pub(crate) use std::thread::{spawn, JoinHandle};
pub(crate) use std::time::Duration;
pub(crate) use std::path::PathBuf;
pub(crate) use std::ffi::OsString;

//#[cfg(test)] mod test_focus {
    //use super::focus::*;
    //#[test] fn test_focus () {

        //struct FocusTest {
            //focused: char,
            //cursor: (usize, usize)
        //}

        //impl HasFocus for FocusTest {
            //type Item = char;
            //fn focused (&self) -> Self::Item {
                //self.focused
            //}
            //fn set_focused (&mut self, to: Self::Item) {
                //self.focused = to
            //}
        //}

        //impl FocusGrid for FocusTest {
            //fn focus_cursor (&self) -> (usize, usize) {
                //self.cursor
            //}
            //fn focus_cursor_mut (&mut self) -> &mut (usize, usize) {
                //&mut self.cursor
            //}
            //fn focus_layout (&self) -> &[&[Self::Item]] {
                //&[
                    //&['a', 'a', 'a', 'b', 'b', 'd'],
                    //&['a', 'a', 'a', 'b', 'b', 'd'],
                    //&['a', 'a', 'a', 'c', 'c', 'd'],
                    //&['a', 'a', 'a', 'c', 'c', 'd'],
                    //&['e', 'e', 'e', 'e', 'e', 'e'],
                //]
            //}
        //}

        //let mut tester = FocusTest { focused: 'a', cursor: (0, 0) };

        //tester.focus_right();
        //assert_eq!(tester.cursor.0, 3);
        //assert_eq!(tester.focused, 'b');

        //tester.focus_down();
        //assert_eq!(tester.cursor.1, 2);
        //assert_eq!(tester.focused, 'c');

    //}
//}
//use crate::*;

//struct TestEngine([u16;4], Vec<Vec<char>>);

//impl Engine for TestEngine {
    //type Unit    = u16;
    //type Size    = [Self::Unit;2];
    //type Area    = [Self::Unit;4];
    //type Input   = Self;
    //type Handled = bool;
    //fn exited (&self) -> bool {
        //true
    //}
//}

//#[derive(Copy, Clone)]
//struct TestArea(u16, u16);

//impl Render<TestEngine> for TestArea {
    //fn min_size (&self, to: [u16;2]) -> Perhaps<[u16;2]> {
        //Ok(Some([to[0], to[1], self.0, self.1]))
    //}
    //fn render (&self, to: &mut TestEngine) -> Perhaps<[u16;4]> {
        //if let Some(layout) = self.layout(to.area())? {
            //for y in layout.y()..layout.y()+layout.h()-1 {
                //for x in layout.x()..layout.x()+layout.w()-1 {
                    //to.1[y as usize][x as usize] = '*';
                //}
            //}
            //Ok(Some(layout))
        //} else {
            //Ok(None)
        //}
    //}
//}

//#[test]
//fn test_plus_minus () -> Usually<()> {
    //let area   = [0, 0, 10, 10];
    //let engine = TestEngine(area, vec![vec![' ';10];10]);
    //let test   = TestArea(4, 4);
    //assert_eq!(test.layout(area)?, Some([0, 0, 4, 4]));
    //assert_eq!(Push::X(1, test).layout(area)?, Some([1, 0, 4, 4]));
    //Ok(())
//}

//#[test]
//fn test_outset_align () -> Usually<()> {
    //let area   = [0, 0, 10, 10];
    //let engine = TestEngine(area, vec![vec![' ';10];10]);
    //let test   = TestArea(4, 4);
    //assert_eq!(test.layout(area)?, Some([0, 0, 4, 4]));
    //assert_eq!(Margin::X(1, test).layout(area)?, Some([0, 0, 6, 4]));
    //assert_eq!(Align::X(test).layout(area)?, Some([3, 0, 4, 4]));
    //assert_eq!(Align::X(Margin::X(1, test)).layout(area)?, Some([2, 0, 6, 4]));
    //assert_eq!(Margin::X(1, Align::X(test)).layout(area)?, Some([2, 0, 6, 4]));
    //Ok(())
//}

////#[test]
////fn test_misc () -> Usually<()> {
    ////let area: [u16;4] = [0, 0, 10, 10];
    ////let test = TestArea(4, 4);
    ////assert_eq!(test.layout(area)?,
        ////Some([0, 0, 4, 4]));
    ////assert_eq!(Align::Center(test).layout(area)?,
        ////Some([3, 3, 4, 4]));
    ////assert_eq!(Align::Center(Stack::down(|add|{
        ////add(&test)?;
        ////add(&test)
    ////})).layout(area)?,
        ////Some([3, 1, 4, 8]));
    ////assert_eq!(Align::Center(Stack::down(|add|{
        ////add(&Margin::XY(2, 2, test))?;
        ////add(&test)
    ////})).layout(area)?,
        ////Some([2, 0, 6, 10]));
    ////assert_eq!(Align::Center(Stack::down(|add|{
        ////add(&Margin::XY(2, 2, test))?;
        ////add(&Padding::XY(2, 2, test))
    ////})).layout(area)?,
        ////Some([2, 1, 6, 8]));
    ////assert_eq!(Stack::down(|add|{
        ////add(&Margin::XY(2, 2, test))?;
        ////add(&Padding::XY(2, 2, test))
    ////}).layout(area)?,
        ////Some([0, 0, 6, 8]));
    ////assert_eq!(Stack::right(|add|{
        ////add(&Stack::down(|add|{
            ////add(&Margin::XY(2, 2, test))?;
            ////add(&Padding::XY(2, 2, test))
        ////}))?;
        ////add(&Align::Center(TestArea(2 ,2)))
    ////}).layout(area)?,
        ////Some([0, 0, 8, 8]));
    ////Ok(())
////}

////#[test]
////fn test_offset () -> Usually<()> {
    ////let area: [u16;4] = [50, 50, 100, 100];
    ////let test = TestArea(3, 3);
    ////assert_eq!(Push::X(1, test).layout(area)?, Some([51, 50, 3, 3]));
    ////assert_eq!(Push::Y(1, test).layout(area)?, Some([50, 51, 3, 3]));
    ////assert_eq!(Push::XY(1, 1, test).layout(area)?, Some([51, 51, 3, 3]));
    ////Ok(())
////}

////#[test]
////fn test_outset () -> Usually<()> {
    ////let area: [u16;4] = [50, 50, 100, 100];
    ////let test = TestArea(3, 3);
    ////assert_eq!(Margin::X(1, test).layout(area)?, Some([49, 50, 5, 3]));
    ////assert_eq!(Margin::Y(1, test).layout(area)?, Some([50, 49, 3, 5]));
    ////assert_eq!(Margin::XY(1, 1, test).layout(area)?, Some([49, 49, 5, 5]));
    ////Ok(())
////}

////#[test]
////fn test_padding () -> Usually<()> {
    ////let area: [u16;4] = [50, 50, 100, 100];
    ////let test = TestArea(3, 3);
    ////assert_eq!(Padding::X(1, test).layout(area)?, Some([51, 50, 1, 3]));
    ////assert_eq!(Padding::Y(1, test).layout(area)?, Some([50, 51, 3, 1]));
    ////assert_eq!(Padding::XY(1, 1, test).layout(area)?, Some([51, 51, 1, 1]));
    ////Ok(())
////}

////#[test]
////fn test_stuff () -> Usually<()>  {
    ////let area: [u16;4] = [0, 0, 100, 100];
    ////assert_eq!("1".layout(area)?,
        ////Some([0, 0, 1, 1]));
    ////assert_eq!("333".layout(area)?,
        ////Some([0, 0, 3, 1]));
    ////assert_eq!(Layers::new(|add|{add(&"1")?;add(&"333")}).layout(area)?,
        ////Some([0, 0, 3, 1]));
    ////assert_eq!(Stack::down(|add|{add(&"1")?;add(&"333")}).layout(area)?,
        ////Some([0, 0, 3, 2]));
    ////assert_eq!(Stack::right(|add|{add(&"1")?;add(&"333")}).layout(area)?,
        ////Some([0, 0, 4, 1]));
    ////assert_eq!(Stack::down(|add|{
        ////add(&Stack::right(|add|{add(&"1")?;add(&"333")}))?;
        ////add(&"55555")
    ////}).layout(area)?,
        ////Some([0, 0, 5, 2]));
    ////let area: [u16;4] = [1, 1, 100, 100];
    ////assert_eq!(Margin::X(1, Stack::right(|add|{add(&"1")?;add(&"333")})).layout(area)?,
        ////Some([0, 1, 6, 1]));
    ////assert_eq!(Margin::Y(1, Stack::right(|add|{add(&"1")?;add(&"333")})).layout(area)?,
        ////Some([1, 0, 4, 3]));
    ////assert_eq!(Margin::XY(1, 1, Stack::right(|add|{add(&"1")?;add(&"333")})).layout(area)?,
        ////Some([0, 0, 6, 3]));
    ////assert_eq!(Stack::down(|add|{
        ////add(&Margin::XY(1, 1, "1"))?;
        ////add(&Margin::XY(1, 1, "333"))
    ////}).layout(area)?,
        ////Some([1, 1, 5, 6]));
    ////let area: [u16;4] = [1, 1, 95, 100];
    ////assert_eq!(Align::Center(Stack::down(|add|{
        ////add(&Margin::XY(1, 1, "1"))?;
        ////add(&Margin::XY(1, 1, "333"))
    ////})).layout(area)?,
        ////Some([46, 48, 5, 6]));
    ////assert_eq!(Align::Center(Stack::down(|add|{
        ////add(&Layers::new(|add|{
            //////add(&Margin::XY(1, 1, Background(Color::Rgb(0,128,0))))?;
            ////add(&Margin::XY(1, 1, "1"))?;
            ////add(&Margin::XY(1, 1, "333"))?;
            //////add(&Background(Color::Rgb(0,128,0)))?;
            ////Ok(())
        ////}))?;
        ////add(&Layers::new(|add|{
            //////add(&Margin::XY(1, 1, Background(Color::Rgb(0,0,128))))?;
            ////add(&Margin::XY(1, 1, "555"))?;
            ////add(&Margin::XY(1, 1, "777777"))?;
            //////add(&Background(Color::Rgb(0,0,128)))?;
            ////Ok(())
        ////}))
    ////})).layout(area)?,
        ////Some([46, 48, 5, 6]));
    ////Ok(())
////}
