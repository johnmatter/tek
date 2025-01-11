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
// this works:
//render!(TuiOut: (self: Groovebox) => self.size.of(
    //Bsp::s(self.toolbar_view(),
    //Bsp::n(self.selector_view(),
    //Bsp::n(self.sample_view(),
    //Bsp::n(self.status_view(),
    //Bsp::w(self.pool_view(), Fill::xy(Bsp::e(self.sampler_view(), &self.editor)))))))));
impl EdnViewData<TuiOut> for &Groovebox {
    fn get_content <'a> (&'a self, item: EdnItem<&'a str>) -> RenderBox<'a, TuiOut> {
        use EdnItem::*;
        match item {
            Nil             => Box::new(()),
            Exp(items)      => Box::new(EdnView::from_items(*self, items.as_slice())),
            Sym(":editor")  => (&self.editor).boxed(),
            Sym(":pool")    => self.pool_view().boxed(),
            Sym(":status")  => self.status_view().boxed(),
            Sym(":toolbar") => self.toolbar_view().boxed(),
            Sym(":sampler") => self.sampler_view().boxed(),
            Sym(":sample")  => self.sample_view().boxed(),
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
    fn toolbar_view (&self) -> impl Content<TuiOut> + use<'_> {
        Fill::x(Fixed::y(2, lay!(
            Fill::x(Align::w(Meter("L/", self.sampler.input_meter[0]))),
            Fill::x(Align::e(Meter("R/", self.sampler.input_meter[1]))),
            Align::x(TransportView::new(true, &self.player.clock)),
        )))
    }
    fn status_view (&self) -> impl Content<TuiOut> + use<'_> {
        row!(
            self.player.play_status(),
            self.player.next_status(),
            self.editor.clip_status(),
            self.editor.edit_status(),
        )
    }
    fn sample_view (&self) -> impl Content<TuiOut> + use<'_> {
        let note_pt = self.editor.note_point();
        let sample_h = if self.compact { 0 } else { 5 };
        Max::y(sample_h, Fill::xy(
            Bsp::a(
                Fill::x(Align::w(Fixed::y(1, SamplerStatus(&self.sampler, note_pt)))),
                SampleViewer::from_sampler(&self.sampler, note_pt))))
    }
    fn pool_view (&self) -> impl Content<TuiOut> + use<'_> {
        let w = self.size.w();
        let pool_w = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
        Fixed::x(if self.compact { 5 } else { pool_w },
            PoolView(self.compact, &self.pool))
    }
    fn sampler_view (&self) -> impl Content<TuiOut> + use<'_> {
        let note_pt = self.editor.note_point();
        let sampler_w = if self.compact { 4 } else { 40 };
        let sampler_y = if self.compact { 1 } else { 0 };
        Fixed::x(sampler_w, Push::y(sampler_y, Fill::y(
            SampleList::new(self.compact, &self.sampler, &self.editor))))
    }
}

audio!(|self: Groovebox, client, scope|{
    let t0 = self.perf.get_t0();
    if Control::Quit == ClockAudio(&mut self.player).process(client, scope) {
        return Control::Quit
    }
    if Control::Quit == PlayerAudio(
        &mut self.player, &mut self.note_buf, &mut self.midi_buf
    ).process(client, scope) {
        return Control::Quit
    }
    if Control::Quit == SamplerAudio(&mut self.sampler).process(client, scope) {
        return Control::Quit
    }
    // TODO move these to editor and sampler:
    for RawMidi { time, bytes } in self.player.midi_ins[0].port.iter(scope) {
        if let LiveEvent::Midi { message, .. } = LiveEvent::parse(bytes).unwrap() {
            match message {
                MidiMessage::NoteOn { ref key, .. } => {
                    self.editor.set_note_point(key.as_int() as usize);
                },
                MidiMessage::Controller { controller, value } => {
                    if let Some(sample) = &self.sampler.mapped[self.editor.note_point()] {
                        sample.write().unwrap().handle_cc(controller, value)
                    }
                }
                _ => {}
            }
        }
    }
    self.perf.update(t0, scope);
    Control::Continue
});

has_clock!(|self: Groovebox|self.player.clock());
pub enum GrooveboxCommand {
    Compact(bool),
    History(isize),
    Clock(ClockCommand),
    Pool(PoolCommand),
    Editor(MidiEditCommand),
    Enqueue(Option<Arc<RwLock<MidiClip>>>),
    Sampler(SamplerCommand),
}

command!(|self: GrooveboxCommand, state: Groovebox|match self {
    Self::Enqueue(clip) => {
        state.player.enqueue_next(clip.as_ref());
        None
    },
    Self::Pool(cmd) => match cmd {
        // autoselect: automatically load selected clip in editor
        PoolCommand::Select(_) => {
            let undo = cmd.delegate(&mut state.pool, Self::Pool)?;
            state.editor.set_clip(state.pool.clip().as_ref());
            undo
        },
        // update color in all places simultaneously
        PoolCommand::Phrase(SetColor(index, _)) => {
            let undo = cmd.delegate(&mut state.pool, Self::Pool)?;
            state.editor.set_clip(state.pool.clip().as_ref());
            undo
        },
        _ => cmd.delegate(&mut state.pool, Self::Pool)?
    },
    Self::Sampler(cmd)     => cmd.delegate(&mut state.sampler, Self::Sampler)?,
    Self::Editor(cmd)      => cmd.delegate(&mut state.editor,  Self::Editor)?,
    Self::Clock(cmd)       => cmd.delegate(state,              Self::Clock)?,
    Self::History(delta)   => { todo!("undo/redo") },
    Self::Compact(compact) => if state.compact != compact {
        state.compact = compact;
        Some(Self::Compact(!compact))
    } else {
        None
    },
});

handle!(TuiIn: |self: Groovebox, input|
    GrooveboxCommand::execute_with_state(self, input.event()));

keymap!(<'a> KEYS_GROOVEBOX = |state: Groovebox, input: Event| GrooveboxCommand {
    // Tab: Toggle compact mode
    key(Tab) => Cmd::Compact(!state.compact),
    // q: Enqueue currently edited clip
    key(Char('q')) => Cmd::Enqueue(state.pool.clip().clone()),
    // 0: Enqueue clip 0 (stop all)
    key(Char('0')) => Cmd::Enqueue(Some(state.pool.clips()[0].clone())),
    // TODO: k: toggle on-screen keyboard
    ctrl(key(Char('k'))) => todo!("keyboard"),
    // Transport: Play from start or rewind to start
    ctrl(key(Char(' '))) => Cmd::Clock(
        if state.clock().is_stopped() { Play(Some(0)) } else { Pause(Some(0)) }
    ),
    // Shift-R: toggle recording
    shift(key(Char('R'))) => Cmd::Sampler(if state.sampler.recording.is_some() {
        SamplerCommand::RecordFinish
    } else {
        SamplerCommand::RecordBegin(u7::from(state.editor.note_point() as u8))
    }),
    // Shift-Del: delete sample
    shift(key(Delete)) => Cmd::Sampler(
        SamplerCommand::SetSample(u7::from(state.editor.note_point() as u8), None)
    ),
    // e: Toggle between editing currently playing or other clip
    //shift(key(Char('e'))) => if let Some((_, Some(playing))) = state.player.play_clip() {
        //let editing  = state.editor.clip().as_ref().map(|p|p.read().unwrap().clone());
        //let selected = state.pool.clip().clone().map(|s|s.read().unwrap().clone());
        //Cmd::Editor(Show(if selected != editing {
            //selected
        //} else {
            //Some(playing.clone())
        //}))
    //} else {
        //return None
    //},
}, if let Some(command) = MidiEditCommand::input_to_command(&state.editor, input) {
    Cmd::Editor(command)
} else if let Some(command) = PoolCommand::input_to_command(&state.pool, input) {
    Cmd::Pool(command)
} else {
    return None
});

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
//render!(TuiOut: (self: Groovebox) => self.size.of(
    //Bsp::s(self.toolbar_view(),
    //Bsp::n(self.selector_view(),
    //Bsp::n(self.sample_view(),
    //Bsp::n(self.status_view(),
    //Bsp::w(self.pool_view(), Fill::xy(Bsp::e(self.sampler_view(), &self.editor)))))))));

//const GROOVEBOX_EDN: &'static str = include_str!("groovebox.edn");

//impl Content<TuiOut> for Groovebox {
    //fn content (&self) -> impl Content<TuiOut> {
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
    ////fn status_view (&self) -> impl Content<TuiOut> + use<'_> {
        ////let note_pt = self.editor.note_point();
        ////Align::w(Fixed::y(1, ))
    ////}
    ////fn pool_view (&self) -> impl Content<TuiOut> + use<'_> {
        ////let w = self.size.w();
        ////let pool_w = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
        ////Fixed::x(if self.compact { 5 } else { pool_w },
            ////)
    ////}
    ////fn sampler_view (&self) -> impl Content<TuiOut> + use<'_> {
        ////let sampler_w = if self.compact { 4 } else { 11 };
        ////let sampler_y = if self.compact { 1 } else { 0 };
        ////Fixed::x(sampler_w, Push::y(sampler_y, Fill::y(
            ////SampleList::new(self.compact, &self.sampler, &self.editor))))
    ////}
////}
