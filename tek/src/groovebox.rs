use crate::*;
use super::*;
use self::GrooveboxCommand as Cmd;
use EdnItem::*;
use ClockCommand::{Play, Pause};
use MidiEditCommand::*;
use MidiPoolCommand::*;
use KeyCode::{Char, Delete, Tab, Up, Down, Left, Right};
use std::marker::ConstParamTy;
pub struct Groovebox {
    pub _jack: Arc<RwLock<JackConnection>>,
    pub player:  MidiPlayer,
    pub pool:    PoolModel,
    pub editor:  MidiEditor,
    pub sampler: Sampler,

    pub compact:  bool,
    pub size:     Measure<TuiOut>,
    pub status:   bool,
    pub note_buf: Vec<u8>,
    pub midi_buf: Vec<Vec<Vec<u8>>>,
    pub perf:     PerfModel,
}
render!(TuiOut: (self: Groovebox) => self.size.of(EdnView::from_source(self, Self::EDN)));
impl EdnViewData<TuiOut> for &Groovebox {
    fn get_content <'a> (&'a self, item: EdnItem<&'a str>) -> RenderBox<'a, TuiOut> {
        use EdnItem::*;
        match item {
            Nil             => Box::new(()),
            Exp(items)      => Box::new(EdnView::from_items(*self, items.as_slice())),
            Sym(":editor")  => (&self.editor).boxed(),
            Sym(":pool")    => self.pool().boxed(),
            Sym(":status")  => self.status().boxed(),
            Sym(":toolbar") => self.toolbar().boxed(),
            Sym(":sampler") => self.sampler().boxed(),
            Sym(":sample")  => self.sample().boxed(),
            _ => panic!("no content for {item:?}")
        }
    }
    fn get_unit (&self, item: EdnItem<&str>) -> u16 {
        use EdnItem::*;
        match item.to_str() {
            ":sample-h"  => if self.compact { 0 } else { 5 },
            ":samples-w" => if self.compact { 4 } else { 11 },
            ":samples-y" => if self.compact { 1 } else { 0 },
            ":pool-w"    => if self.compact { 5 } else {
                let w = self.size.w();
                if w > 60 { 20 } else if w > 40 { 15 } else { 10 }
            },
            _ => 0
        }
    }
}
impl Groovebox {
    const EDN: &'static str = include_str!("groovebox.edn");
    fn toolbar (&self) -> impl Content<TuiOut> + use<'_> {
        Fill::x(Fixed::y(2, lay!(
            Fill::x(Align::w(Meter("L/", self.sampler.input_meter[0]))),
            Fill::x(Align::e(Meter("R/", self.sampler.input_meter[1]))),
            Align::x(TransportView::new(true, &self.player.clock)),
        )))
    }
    fn status (&self) -> impl Content<TuiOut> + use<'_> {
        row!(
            self.player.play_status(),
            self.player.next_status(),
            self.editor.clip_status(),
            self.editor.edit_status(),
        )
    }
    fn sample (&self) -> impl Content<TuiOut> + use<'_> {
        let note_pt = self.editor.note_point();
        let sample_h = if self.compact { 0 } else { 5 };
        Max::y(sample_h, Fill::xy(
            Bsp::a(
                Fill::x(Align::w(Fixed::y(1, self.sampler.status(note_pt)))),
                self.sampler.viewer(note_pt))))
    }
    fn pool (&self) -> impl Content<TuiOut> + use<'_> {
        let w = self.size.w();
        let pool_w = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
        Fixed::x(if self.compact { 5 } else { pool_w },
            PoolView(self.compact, &self.pool))
    }
    fn sampler (&self) -> impl Content<TuiOut> + use<'_> {
        let note_pt = self.editor.note_point();
        let sampler_w = if self.compact { 4 } else { 40 };
        let sampler_y = if self.compact { 1 } else { 0 };
        Fixed::x(sampler_w, Push::y(sampler_y, Fill::y(self.sampler.list(self.compact, &self.editor))))
    }
}
has_clock!(|self: Groovebox|self.player.clock());

///// Status bar for sequencer app
//#[derive(Clone)]
//pub struct GrooveboxStatus {
    //pub(crate) width:   usize,
    //pub(crate) cpu:     Option<String>,
    //pub(crate) size:    String,
    //pub(crate) playing: bool,
//}
//from!(|state: &Groovebox|GrooveboxStatus = {
    //let samples = state.clock().chunk.load(Relaxed);
    //let rate    = state.clock().timebase.sr.get();
    //let buffer  = samples as f64 / rate;
    //let width   = state.size.w();
    //Self {
        //width,
        //playing: state.clock().is_rolling(),
        //cpu:     state.perf.percentage().map(|cpu|format!("│{cpu:.01}%")),
        //size:    format!("{}x{}│", width, state.size.h()),
    //}
//});
//render!(TuiOut: (self: GrooveboxStatus) => Fixed::y(2, lay!(
    //Self::help(),
    //Fill::xy(Align::se(Tui::fg_bg(TuiTheme::orange(), TuiTheme::g(25), self.stats()))),
//)));
//impl GrooveboxStatus {
    //fn help () -> impl Content<TuiOut> {
        //let single = |binding, command|row!(" ", col!(
            //Tui::fg(TuiTheme::yellow(), binding),
            //command
        //));
        //let double = |(b1, c1), (b2, c2)|col!(
            //row!("  ", Tui::fg(TuiTheme::yellow(), b1), " ", c1,),
            //row!("  ", Tui::fg(TuiTheme::yellow(), b2), " ", c2,),
        //);
        //Tui::fg_bg(TuiTheme::g(255), TuiTheme::g(50), row!(
            //single("SPACE", "play/pause"),
            //double(("▲▼▶◀", "cursor"),  ("Ctrl", "scroll"),  ),
            //double(("a",    "append"),  ("s",    "set note"),),
            //double((",.",   "length"),  ("<>",   "triplet"), ),
            //double(("[]",   "phrase"),  ("{}",   "order"),   ),
            //double(("q",    "enqueue"), ("e",    "edit"),    ),
            //double(("c",    "color"),   ("",     ""),),
        //))
    //}
    //fn stats (&self) -> impl Content<TuiOut> + use<'_> {
        //row!(&self.cpu, &self.size)
    //}
//}
//macro_rules! edn_context {
    //($Struct:ident |$l:lifetime, $state:ident| {
        //$($key:literal = $field:ident: $Type:ty => $expr:expr,)*
    //}) => {

        //#[derive(Default)]
        //pub struct EdnView<$l> { $($field: Option<$Type>),* }

        //impl<$l> EdnView<$l> {
            //pub fn parse <'e> (edn: &[Edn<'e>]) -> impl Fn(&$Struct) + use<'e> {
                //let imports = Self::imports_all(edn);
                //move |state| {
                    //let mut context = EdnView::default();
                    //for import in imports.iter() {
                        //context.import(state, import)
                    //}
                //}
            //}
            //fn imports_all <'e> (edn: &[Edn<'e>]) -> Vec<&'e str> {
                //let mut imports = vec![];
                //for edn in edn.iter() {
                    //for import in Self::imports_one(edn) {
                        //imports.push(import);
                    //}
                //}
                //imports
            //}
            //fn imports_one <'e> (edn: &Edn<'e>) -> Vec<&'e str> {
                //match edn {
                    //Edn::Symbol(import) => vec![import],
                    //Edn::List(edn) => Self::imports_all(edn.as_slice()),
                    //_ => vec![],
                //}
            //}
            //pub fn import (&mut self, $state: &$l$Struct, key: &str) {
                //match key {
                    //$($key => self.$field = Some($expr),)*
                    //_ => {}
                //}
            //}
        //}
    //}
//}

////impl Groovebox {
    ////fn status (&self) -> impl Content<TuiOut> + use<'_> {
        ////let note_pt = self.editor.note_point();
        ////Align::w(Fixed::y(1, ))
    ////}
    ////fn pool (&self) -> impl Content<TuiOut> + use<'_> {
        ////let w = self.size.w();
        ////let pool_w = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
        ////Fixed::x(if self.compact { 5 } else { pool_w },
            ////)
    ////}
    ////fn sampler (&self) -> impl Content<TuiOut> + use<'_> {
        ////let sampler_w = if self.compact { 4 } else { 11 };
        ////let sampler_y = if self.compact { 1 } else { 0 };
        ////Fixed::x(sampler_w, Push::y(sampler_y, Fill::y(
            ////SampleList::new(self.compact, &self.sampler, &self.editor))))
    ////}
////}
