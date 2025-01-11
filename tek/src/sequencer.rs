use crate::*;
use ClockCommand::{Play, Pause};
use KeyCode::{Tab, Char};
use SequencerCommand as Cmd;
use MidiEditCommand::*;
use MidiPoolCommand::*;
render!(TuiOut: (self: Sequencer) => self.size.of(EdnView::from_source(self, Self::EDN)));
/// Root view for standalone `tek_sequencer`.
pub struct Sequencer {
    pub _jack: Arc<RwLock<JackConnection>>,

    pub pool:   PoolModel,
    pub editor: MidiEditor,
    pub player: MidiPlayer,

    pub transport: bool,
    pub selectors: bool,
    pub compact:   bool,

    pub size:      Measure<TuiOut>,
    pub status:    bool,
    pub note_buf:  Vec<u8>,
    pub midi_buf:  Vec<Vec<Vec<u8>>>,
    pub perf:      PerfModel,
}
impl EdnViewData<TuiOut> for &Sequencer {
    fn get_content <'a> (&'a self, item: EdnItem<&'a str>) -> RenderBox<'a, TuiOut> {
        use EdnItem::*;
        match item {
            Nil             => Box::new(()),
            Exp(items)      => Box::new(EdnView::from_items(*self, items.as_slice())),
            Sym(":editor")  => (&self.editor).boxed(),
            Sym(":pool")    => self.pool_view().boxed(),
            Sym(":status")  => self.status_view().boxed(),
            Sym(":toolbar") => self.toolbar_view().boxed(),
            _ => panic!("no content for {item:?}")
        }
    }
}
impl Sequencer {
    const EDN: &'static str = include_str!("sequencer.edn");
    fn toolbar_view (&self) -> impl Content<TuiOut> + use<'_> {
        Fill::x(Fixed::y(2, Align::x(TransportView::new(true, &self.player.clock))))
    }
    fn status_view (&self) -> impl Content<TuiOut> + use<'_> {
        Bsp::e(
            When(self.selectors, Bsp::e(
                self.player.play_status(),
                self.player.next_status(),
            )),
            Bsp::e(
                self.editor.clip_status(),
                self.editor.edit_status(),
            )
        )
    }
    fn pool_view (&self) -> impl Content<TuiOut> + use<'_> {
        let w = self.size.w();
        let clip_w = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
        let pool_w = if self.pool.visible { clip_w } else { 0 };
        let pool = Pull::y(1, Fill::y(Align::e(PoolView(self.pool.visible, &self.pool))));
        Fixed::x(pool_w, Align::e(Fill::y(PoolView(self.compact, &self.pool))))
    }
    fn help () -> impl Content<TuiOut> {
        let single = |binding, command|row!(" ", col!(
            Tui::fg(TuiTheme::yellow(), binding),
            command
        ));
        let double = |(b1, c1), (b2, c2)|col!(
            row!("  ", Tui::fg(TuiTheme::yellow(), b1), " ", c1,),
            row!("  ", Tui::fg(TuiTheme::yellow(), b2), " ", c2,),
        );
        Tui::fg_bg(TuiTheme::g(255), TuiTheme::g(50), row!(
            single("SPACE", "play/pause"),
            double(("▲▼▶◀", "cursor"),  ("Ctrl", "scroll"),  ),
            double(("a",    "append"),  ("s",    "set note"),),
            double((",.",   "length"),  ("<>",   "triplet"), ),
            double(("[]",   "clip"),  ("{}",   "order"),   ),
            double(("q",    "enqueue"), ("e",    "edit"),    ),
            double(("c",    "color"),   ("",     ""),),
        ))
    }
}
has_size!(<TuiOut>|self:Sequencer|&self.size);
has_clock!(|self:Sequencer|&self.player.clock);
has_clips!(|self:Sequencer|self.pool.clips);
has_editor!(|self:Sequencer|self.editor);
