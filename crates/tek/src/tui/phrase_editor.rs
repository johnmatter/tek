use crate::*;
use Ordering::Relaxed;
use KeyCode::{Char, Up, Down, Left, Right};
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
        let length     = ||state.phrase().as_ref().map(|p|p.read().unwrap().length).unwrap_or(1);
        let note_lo    = ||state.note_lo();
        let time_start = ||state.time_start();
        let time_zoom  = ||state.time_zoom();
        let time_lock  = ||state.time_lock();
        let note_point = ||state.note_point();
        let time_point = ||state.time_point();
        let note_len   = ||state.note_len();
        Some(match from.event() {
            key_pat!(Ctrl-Alt-Up)    => SetNoteScroll(note_point() + 3),
            key_pat!(Ctrl-Alt-Down)  => SetNoteScroll(note_point().saturating_sub(3)),
            key_pat!(Ctrl-Alt-Left)  => SetTimeScroll(time_point().saturating_sub(time_zoom())),
            key_pat!(Ctrl-Alt-Right) => SetTimeScroll((time_point() + time_zoom()) % length()),
            key_pat!(Ctrl-Up)        => SetNoteScroll(note_lo() + 1),
            key_pat!(Ctrl-Down)      => SetNoteScroll(note_lo().saturating_sub(1)),
            key_pat!(Ctrl-Left)      => SetTimeScroll(time_start().saturating_sub(note_len())),
            key_pat!(Ctrl-Right)     => SetTimeScroll(time_start() + note_len()),
            key_pat!(Alt-Up)         => SetNoteCursor(note_point() + 3),
            key_pat!(Alt-Down)       => SetNoteCursor(note_point().saturating_sub(3)),
            key_pat!(Alt-Left)       => SetTimeCursor(time_point().saturating_sub(time_zoom())),
            key_pat!(Alt-Right)      => SetTimeCursor((time_point() + time_zoom()) % length()),
            key_pat!(Up)             => SetNoteCursor(note_point() + 1),
            key_pat!(Down)           => SetNoteCursor(note_point().saturating_sub(1)),
            key_pat!(Left)           => SetTimeCursor(time_point().saturating_sub(note_len())),
            key_pat!(Right)          => SetTimeCursor((time_point() + note_len()) % length()),
            key_pat!(Char('`'))      => ToggleDirection,
            key_pat!(Char('z'))      => SetTimeLock(!time_lock()),
            key_pat!(Char('-'))      => SetTimeZoom(next_note_length(time_zoom())),
            key_pat!(Char('_'))      => SetTimeZoom(next_note_length(time_zoom())),
            key_pat!(Char('='))      => SetTimeZoom(prev_note_length(time_zoom())),
            key_pat!(Char('+'))      => SetTimeZoom(prev_note_length(time_zoom())),
            key_pat!(Char('a'))      => AppendNote,
            key_pat!(Char('s'))      => PutNote,
            key_pat!(Char(','))      => SetNoteLength(prev_note_length(note_len())), // TODO: no 3plet
            key_pat!(Char('.'))      => SetNoteLength(next_note_length(note_len())),
            key_pat!(Char('<'))      => SetNoteLength(prev_note_length(note_len())), // TODO: 3plet
            key_pat!(Char('>'))      => SetNoteLength(next_note_length(note_len())),
            // TODO: key_pat!(Char('/')) => // toggle 3plet
            // TODO: key_pat!(Char('?')) => // toggle dotted
            _ => return None
        })
    }
}

impl Command<PhraseEditorModel> for PhraseCommand {
    fn execute (self, state: &mut PhraseEditorModel) -> Perhaps<Self> {
        use PhraseCommand::*;
        match self {
            Show(phrase)     => { state.set_phrase(phrase.as_ref()); },
            PutNote          => { state.put_note(false); },
            AppendNote       => { state.put_note(true); },
            SetTimeZoom(x)   => { state.set_time_zoom(x); },
            SetTimeLock(x)   => { state.set_time_lock(x); },
            SetTimeScroll(x) => { state.set_time_start(x); },
            SetNoteScroll(x) => { state.set_note_lo(x.min(127)); },
            SetNoteLength(x) => { state.set_note_len(x); },
            SetTimeCursor(x) => {
                state.set_time_point(x);
                state.autoscroll();
            },
            SetNoteCursor(note) => {
                state.set_note_point(note.min(127));
                state.autoscroll();
            },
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
render!(<Tui>|self: PhraseEditorModel|&self.mode);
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

impl MidiViewport<Tui> for PhraseEditorModel {}

impl MidiRange for PhraseEditorModel {
    fn time_zoom (&self) -> usize { self.mode.time_zoom() }
    fn set_time_zoom (&mut self, x: usize) { self.mode.set_time_zoom(x); }
    fn time_lock (&self) -> bool { self.mode.time_lock() }
    fn set_time_lock (&self, x: bool) { self.mode.set_time_lock(x); }
    fn time_start (&self) -> usize { self.mode.time_start() }
    fn set_time_start (&self, x: usize) { self.mode.set_time_start(x); }
    fn set_note_lo (&self, x: usize) { self.mode.set_note_lo(x); }
    fn note_lo (&self) -> usize { self.mode.note_lo() }
    fn note_axis (&self) -> usize { self.mode.note_axis() }
    fn time_axis (&self) -> usize { self.mode.time_axis() }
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

impl From<&Arc<RwLock<Phrase>>> for PhraseEditorModel {
    fn from (phrase: &Arc<RwLock<Phrase>>) -> Self {
        let mut model = Self::from(Some(phrase.clone()));
        model.redraw();
        model
    }
}

impl From<Option<Arc<RwLock<Phrase>>>> for PhraseEditorModel {
    fn from (phrase: Option<Arc<RwLock<Phrase>>>) -> Self {
        let mut model = Self::default();
        *model.phrase_mut() = phrase;
        model.redraw();
        model
    }
}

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
                self.0.time_start(),
                self.0.time_end(),
                self.0.time_axis(),
                self.0.time_zoom()))
        ])))?;
        add(&Fixed::wh(25, 3, col!(![
            field(" Note", format!("{:4} ({:3}) {:4}",
                to_note_name(self.0.note_point()),
                self.0.note_point(),
                self.0.note_len())),
            field(" View", format!("{}-{} ({})",
                to_note_name(self.0.note_lo()),
                to_note_name(self.0.note_hi()),
                self.0.note_axis()))
        ])))?;
        add(&Fixed::wh(16, 3, col!(![
            row!(!["TimeLock ", Tui::bold(true, format!("{}", self.0.time_lock()))])])))?;
        Ok(())
    }))))
}));
