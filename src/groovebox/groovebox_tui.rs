use crate::*;
use super::*;
use std::marker::ConstParamTy;
use tek_engine::Render;
use Item::*;

impl EdnLayout<Tui> for Groovebox {
    fn get_bool (&self, item: &Item<&str>) -> bool { todo!() }
    fn get_unit (&self, item: &Item<&str>) -> u16 {
        match item {
            Sym(":sample-h")  => if self.compact { 0 } else { 5 },
            Sym(":samples-w") => if self.compact { 4 } else { 11 },
            Sym(":samples-y") => if self.compact { 1 } else { 0 },
            Sym(":pool-w")    => if self.compact { 5 } else {
                let w = self.size.w(); 
                if w > 60 { 20 } else if w > 40 { 15 } else { 10 }
            },
            _ => 0
        }
    }
    fn get_content (&self, item: &Item<&str>) -> Box<dyn Render<Tui> + '_> {
        match item {
            Sym(":input-meter-l") => Box::new(Meter("L/", self.sampler.input_meter[0])),
            Sym(":input-meter-r") => Box::new(Meter("R/", self.sampler.input_meter[1])),

            Sym(":transport") => Box::new(TransportView::new(true, &self.player.clock)),
            Sym(":clip-play") => Box::new(ClipSelected::play_phrase(&self.player)),
            Sym(":clip-next") => Box::new(ClipSelected::next_phrase(&self.player)),
            Sym(":clip-edit") => Box::new(MidiEditClip(&self.editor)),
            Sym(":edit-stat") => Box::new(MidiEditStatus(&self.editor)),
            Sym(":pool-view") => Box::new(PoolView(self.compact, &self.pool)),
            Sym(":midi-view") => Box::new(&self.editor),

            Sym(":sample-view") => Box::new(SampleViewer::from_sampler(
                &self.sampler, self.editor.note_point())),
            Sym(":sample-stat") => Box::new(SamplerStatus(
                &self.sampler, self.editor.note_point())),
            Sym(":samples-view") => Box::new(SampleList::new(
                self.compact, &self.sampler, &self.editor)),

            _ => Box::new(())
        }
    }
}

render!(Tui: (self: Groovebox) => self.size.of(
    Bsp::s(self.toolbar_view(),
    Bsp::n(self.selector_view(),
    Bsp::n(self.sample_view(),
    Bsp::n(self.status_view(),
    Bsp::w(self.pool_view(), Fill::xy(Bsp::e(self.sampler_view(), &self.editor)))))))));

impl Groovebox {
    fn toolbar_view (&self) -> impl Content<Tui> + use<'_> {
        Fill::x(Fixed::y(2, lay!(
            Align::w(Meter("L/", self.sampler.input_meter[0])),
            Align::e(Meter("R/", self.sampler.input_meter[1])),
            Align::x(TransportView::new(true, &self.player.clock)),
        )))
    }
    fn selector_view (&self) -> impl Content<Tui> + use<'_> {
        row!(
            ClipSelected::play_phrase(&self.player),
            ClipSelected::next_phrase(&self.player),
            MidiEditClip(&self.editor),
            MidiEditStatus(&self.editor),
        )
    }
    fn sample_view (&self) -> impl Content<Tui> + use<'_> {
        let note_pt = self.editor.note_point();
        let sample_h = if self.compact { 0 } else { 5 };
        Max::y(sample_h, Fill::xy(
            SampleViewer::from_sampler(&self.sampler, note_pt)))
    }
    fn status_view (&self) -> impl Content<Tui> + use<'_> {
        let note_pt = self.editor.note_point();
        Align::w(Fixed::y(1, SamplerStatus(&self.sampler, note_pt)))
    }
    fn pool_view (&self) -> impl Content<Tui> + use<'_> {
        let w = self.size.w();
        let pool_w = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
        Fixed::x(if self.compact { 5 } else { pool_w },
            PoolView(self.compact, &self.pool))
    }
    fn sampler_view (&self) -> impl Content<Tui> + use<'_> {
        let sampler_w = if self.compact { 4 } else { 11 };
        let sampler_y = if self.compact { 1 } else { 0 };
        Fixed::x(sampler_w, Push::y(sampler_y, Fill::y(
            SampleList::new(self.compact, &self.sampler, &self.editor))))
    }
}

//render!(Tui: (self: Groovebox) => self.size.of(
    //Bsp::s(self.toolbar_view(),
    //Bsp::n(self.selector_view(),
    //Bsp::n(self.sample_view(),
    //Bsp::n(self.status_view(),
    //Bsp::w(self.pool_view(), Fill::xy(Bsp::e(self.sampler_view(), &self.editor)))))))));

//const GROOVEBOX_EDN: &'static str = include_str!("groovebox.edn");

//impl Content<Tui> for Groovebox {
    //fn content (&self) -> impl Content<Tui> {
        //EdnView::parse(self.edn.as_slice())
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
    ////fn status_view (&self) -> impl Content<Tui> + use<'_> {
        ////let note_pt = self.editor.note_point();
        ////Align::w(Fixed::y(1, ))
    ////}
    ////fn pool_view (&self) -> impl Content<Tui> + use<'_> {
        ////let w = self.size.w();
        ////let pool_w = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
        ////Fixed::x(if self.compact { 5 } else { pool_w },
            ////)
    ////}
    ////fn sampler_view (&self) -> impl Content<Tui> + use<'_> {
        ////let sampler_w = if self.compact { 4 } else { 11 };
        ////let sampler_y = if self.compact { 1 } else { 0 };
        ////Fixed::x(sampler_w, Push::y(sampler_y, Fill::y(
            ////SampleList::new(self.compact, &self.sampler, &self.editor))))
    ////}
////}
