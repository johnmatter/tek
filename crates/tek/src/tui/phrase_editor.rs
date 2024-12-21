use crate::*;
use KeyCode::{Char, Up, Down, Left, Right, Enter};
use PhraseCommand::*;

pub trait HasEditor {
    fn editor (&self) -> &PhraseEditorModel;
}

#[macro_export] macro_rules! has_editor {
    (|$self:ident:$Struct:ident$(<$($L:lifetime),*$($T:ident$(:$U:path)?),*>)?|$cb:expr) => {
        impl $(<$($L),*$($T $(: $U)?),*>)? HasEditor for $Struct $(<$($L),*$($T),*>)? {
            fn editor (&$self) -> &PhraseEditorModel { &$cb }
        }
    }
}

#[derive(Clone, Debug)]
pub enum PhraseCommand {
    // TODO: 1-9 seek markers that by default start every 8th of the phrase
    AppendNote,
    PutNote,
    SetNoteCursor(usize),
    SetNoteLength(usize),
    SetNoteScroll(usize),
    SetTimeCursor(usize),
    SetTimeScroll(usize),
    SetTimeZoom(usize),
    SetTimeLock(bool),
    Show(Option<Arc<RwLock<Phrase>>>),
    ToggleDirection,
}

impl InputToCommand<Tui, PhraseEditorModel> for PhraseCommand {
    fn input_to_command (state: &PhraseEditorModel, from: &TuiInput) -> Option<Self> {
        return state.to_editor_command(from)
    }
}

impl PhraseEditorModel {
    fn to_editor_command (&self, from: &TuiInput) -> Option<PhraseCommand> {
        event_map!([
            (kexp!(Ctrl-Alt-Up),    &|state: &Self|SetNoteScroll(state.note_point() + 3)),
            (kexp!(Ctrl-Alt-Down),  &|state: &Self|SetNoteScroll(state.note_point().saturating_sub(3))),
            (kexp!(Ctrl-Alt-Left),  &|state: &Self|SetTimeScroll(state.time_point().saturating_sub(state.time_zoom().get()))),
            (kexp!(Ctrl-Alt-Right), &|state: &Self|SetTimeScroll((state.time_point() + state.time_zoom().get()) % state.phrase_length().get())),
            (kexp!(Ctrl-Up),        &|state: &Self|SetNoteScroll(state.note_lo().get() + 1)),
            (kexp!(Ctrl-Down),      &|state: &Self|SetNoteScroll(state.note_lo().get().saturating_sub(1))),
            (kexp!(Ctrl-Left),      &|state: &Self|SetTimeScroll(state.time_start().get().saturating_sub(state.note_len()))),
            (kexp!(Ctrl-Right),     &|state: &Self|SetTimeScroll(state.time_start().get() + state.note_len())),
            (kexp!(Alt-Up),         &|state: &Self|SetNoteCursor(state.note_point().get() + 3)),
            (kexp!(Alt-Down),       &|state: &Self|SetNoteCursor(state.note_point().get().saturating_sub(3))),
            (kexp!(Alt-Left),       &|state: &Self|SetTimeCursor(state.time_point().get().saturating_sub(state.time_zoom()))),
            (kexp!(Alt-Right),      &|state: &Self|SetTimeCursor((state.time_point().get() + state.time_zoom().get()) % state.phrase_length().get())),
            (kexp!(Up),             &|state: &Self|SetNoteCursor(state.note_point().get() + 1)),
            (kexp!(Down),           &|state: &Self|SetNoteCursor(state.note_point().get().saturating_sub(1))),
            (kexp!(Left),           &|state: &Self|SetTimeCursor(state.time_point().get().saturating_sub(state.note_len()))),
            (kexp!(Right),          &|state: &Self|SetTimeCursor((state.time_point().get() + state.note_len().get()) % state.phrase_length().get())),
            (kexp!(Char('z')),      &|state: &Self|SetTimeLock(!state.time_lock().get())),
            (kexp!(Char('-')),      &|state: &Self|SetTimeZoom(Note::next(state.time_zoom().get()))),
            (kexp!(Char('_')),      &|state: &Self|SetTimeZoom(Note::next(state.time_zoom().get()))),
            (kexp!(Char('=')),      &|state: &Self|SetTimeZoom(Note::prev(state.time_zoom().get()))),
            (kexp!(Char('+')),      &|state: &Self|SetTimeZoom(Note::prev(state.time_zoom().get()))),
            (kexp!(Enter),          &|state: &Self|PutNote),
            (kexp!(Ctrl-Enter),     &|state: &Self|AppendNote),
            (kexp!(Char(',')),      &|state: &Self|SetNoteLength(Note::prev(state.note_len().get()))), // TODO: no 3plet
            (kexp!(Char('.')),      &|state: &Self|SetNoteLength(Note::next(state.note_len().get()))),
            (kexp!(Char('<')),      &|state: &Self|SetNoteLength(Note::prev(state.note_len().get()))), // TODO: 3plet
            (kexp!(Char('>')),      &|state: &Self|SetNoteLength(Note::next(state.note_len().get()))),
            //key_pat!(Char('`'))       -> ToggleDirection,
            //// TODO: key_pat!(Char('/')) => // toggle 3plet
            //// TODO: key_pat!(Char('?')) => // toggle dotted
        ]).handle(self, from.event())
    }
}

impl Command<PhraseEditorModel> for PhraseCommand {
    fn execute (self, state: &mut PhraseEditorModel) -> Perhaps<Self> {
        use PhraseCommand::*;
        match self {
            Show(phrase)        => { state.set_phrase(phrase.as_ref());   },
            PutNote             => { state.put_note(false);               },
            AppendNote          => { state.put_note(true);                },
            SetTimeZoom(x)      => { state.time_zoom().set(x); state.redraw(); },
            SetTimeLock(x)      => { state.time_lock().set(x);            },
            SetTimeScroll(x)    => { state.time_start().set(x);           },
            SetNoteScroll(x)    => { state.note_lo().set(x.min(127));     },
            SetNoteLength(x)    => { state.set_note_len(x);               },
            SetTimeCursor(x)    => { state.set_time_point(x);             },
            SetNoteCursor(note) => { state.set_note_point(note.min(127)); },
            _ => todo!("{:?}", self)
        }
        Ok(None)
    }
}

/// Contains state for viewing and editing a phrase
pub struct PhraseEditorModel {
    /// Renders the phrase
    pub mode: Box<dyn PhraseViewMode>,
    pub size: Measure<Tui>
}

impl Default for PhraseEditorModel {
    fn default () -> Self {
        let mut mode = Box::new(PianoHorizontal::new(None));
        mode.redraw();
        Self { mode, size: Measure::new() }
    }
}

has_size!(<Tui>|self:PhraseEditorModel|&self.size);
render!(<Tui>|self: PhraseEditorModel|{
    self.autoscroll();
    self.autozoom();
    &self.mode
});
//render!(<Tui>|self: PhraseEditorModel|lay!(|add|{add(&self.size)?;add(self.mode)}));//bollocks

pub trait PhraseViewMode: Render<Tui> + HasSize<Tui> + MidiRange + MidiPoint + Debug + Send + Sync {
    fn buffer_size (&self, phrase: &Phrase) -> (usize, usize);
    fn redraw (&mut self);
    fn phrase (&self) -> &Option<Arc<RwLock<Phrase>>>;
    fn phrase_mut (&mut self) -> &mut Option<Arc<RwLock<Phrase>>>;
    fn set_phrase (&mut self, phrase: Option<&Arc<RwLock<Phrase>>>) {
        *self.phrase_mut() = phrase.map(|p|p.clone());
        self.redraw();
    }
}

impl MidiView<Tui> for PhraseEditorModel {}

impl MidiRange for PhraseEditorModel {
    fn time_len   (&self) -> &AtomicUsize { self.mode.time_len()   }
    fn time_zoom  (&self) -> &AtomicUsize { self.mode.time_zoom()  }
    fn time_lock  (&self) -> &AtomicBool  { self.mode.time_lock()  }
    fn time_start (&self) -> &AtomicUsize { self.mode.time_start() }
    fn note_lo    (&self) -> &AtomicUsize { self.mode.note_lo()    }
    fn note_axis  (&self) -> &AtomicUsize { self.mode.note_axis()  }
    fn time_axis  (&self) -> &AtomicUsize { self.mode.time_axis()  }
}

impl MidiPoint for PhraseEditorModel {
    fn note_len (&self) -> usize { self.mode.note_len()}
    fn set_note_len (&self, x: usize) { self.mode.set_note_len(x) }
    fn note_point (&self) -> usize { self.mode.note_point() }
    fn set_note_point (&self, x: usize) { self.mode.set_note_point(x) }
    fn time_point (&self) -> usize { self.mode.time_point() }
    fn set_time_point (&self, x: usize) { self.mode.set_time_point(x) }
}

impl PhraseViewMode for PhraseEditorModel {
    fn buffer_size (&self, phrase: &Phrase) -> (usize, usize) {
        self.mode.buffer_size(phrase)
    }
    fn redraw (&mut self) {
        self.mode.redraw()
    }
    fn phrase (&self) -> &Option<Arc<RwLock<Phrase>>> {
        self.mode.phrase()
    }
    fn phrase_mut (&mut self) -> &mut Option<Arc<RwLock<Phrase>>> {
        self.mode.phrase_mut()
    }
    fn set_phrase (&mut self, phrase: Option<&Arc<RwLock<Phrase>>>) {
        self.mode.set_phrase(phrase)
    }
}

impl PhraseEditorModel {
    /// Put note at current position
    pub fn put_note (&mut self, advance: bool) {
        let mut redraw = false;
        if let Some(phrase) = self.phrase() {
            let mut phrase = phrase.write().unwrap();
            let note_start = self.time_point();
            let note_point = self.note_point();
            let note_len   = self.note_len();
            let note_end   = note_start + note_len;
            let key: u7    = u7::from(note_point as u8);
            let vel: u7    = 100.into();
            let length     = phrase.length;
            let note_end   = note_end % length;
            let note_on = MidiMessage::NoteOn { key, vel };
            if !phrase.notes[note_start].iter().any(|msg|*msg == note_on) {
                phrase.notes[note_start].push(note_on);
            }
            let note_off = MidiMessage::NoteOff { key, vel };
            if !phrase.notes[note_end].iter().any(|msg|*msg == note_off) {
                phrase.notes[note_end].push(note_off);
            }
            if advance {
                self.set_time_point(note_end);
            }
            redraw = true;
        }
        if redraw {
            self.mode.redraw();
        }
    }
}

from!(|phrase: &Arc<RwLock<Phrase>>|PhraseEditorModel = {
    let mut model = Self::from(Some(phrase.clone()));
    model.redraw();
    model
});

from!(|phrase: Option<Arc<RwLock<Phrase>>>|PhraseEditorModel = {
    let mut model = Self::default();
    *model.phrase_mut() = phrase;
    model.redraw();
    model
});

impl std::fmt::Debug for PhraseEditorModel {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("PhraseEditorModel")
            .field("mode", &self.mode)
            .finish()
    }
}

pub struct PhraseEditStatus<'a>(pub &'a PhraseEditorModel);
render!(<Tui>|self:PhraseEditStatus<'a>|row!(|add|{
    let (color, name, length, looped) = if let Some(phrase) = self.0.phrase().as_ref().map(|p|p.read().unwrap()) {
        (phrase.color, phrase.name.clone(), phrase.length, phrase.looped)
    } else {
        (ItemPalette::from(TuiTheme::g(64)), String::new(), 0, false)
    };
    let bg = color.base.rgb;
    let fg = color.lightest.rgb;
    let field = move|x, y|row!([
        Tui::fg_bg(color.lightest.rgb, Color::Reset, Tui::bold(true, x)),
        Tui::fg_bg(color.lighter.rgb,  Color::Reset, Tui::bold(true, "│")),
        &y
    ]);
    add(&Fill::w(Tui::fg_bg(fg, bg, row!(|add|{
        add(&Fixed::wh(26, 3, col!(![
            field("   Edit", format!("{name}")),
            field(" Length", format!("{length}")),
            field("   Loop", format!("{looped}")),
        ])))?;
        add(&Fixed::wh(25, 3, col!(![
            field(" Time", format!("{}",
                self.0.time_point())),
            field(" View", format!("{}-{} ({}*{})",
                self.0.time_start().get(),
                self.0.time_end(),
                self.0.time_axis().get(),
                self.0.time_zoom().get()))
        ])))?;
        add(&Fixed::wh(25, 3, col!(![
            field(" Note", format!("{:4} ({:3}) {:4}",
                to_note_name(self.0.note_point()),
                self.0.note_point(),
                self.0.note_len())),
            field(" View", format!("{}-{} ({})",
                to_note_name(self.0.note_lo().get()),
                to_note_name(self.0.note_hi()),
                self.0.note_axis().get()))
        ])))?;
        add(&Fixed::wh(16, 3, col!(![
            row!(!["TimeLock ", Tui::bold(true, format!("{}", self.0.time_lock().get()))])])))?;
        Ok(())
    }))))
}));
