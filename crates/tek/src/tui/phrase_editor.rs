use crate::*;

pub trait HasEditor {
    fn editor (&self) -> &PhraseEditorModel;
    fn editor_focused (&self) -> bool;
    fn editor_entered (&self) -> bool;
}

/// Contains state for viewing and editing a phrase
pub struct PhraseEditorModel {
    /// Phrase being played
    pub(crate) phrase:     Option<Arc<RwLock<Phrase>>>,
    pub(crate) view_mode:  Box<dyn PhraseViewMode>,
    pub(crate) edit_mode:  PhraseEditMode,
    // Lowest note displayed
    pub(crate) note_lo:    AtomicUsize,
    /// Note coordinate of cursor
    pub(crate) note_point: AtomicUsize,
    /// Length of note that will be inserted, in pulses
    pub(crate) note_len:   usize,
    /// Notes currently held at input
    pub(crate) notes_in:   Arc<RwLock<[bool; 128]>>,
    /// Notes currently held at output
    pub(crate) notes_out:  Arc<RwLock<[bool; 128]>>,
    /// Earliest time displayed
    pub(crate) time_start: AtomicUsize,
    /// Time coordinate of cursor
    pub(crate) time_point: AtomicUsize,
    /// Current position of global playhead
    pub(crate) now:        Arc<Pulse>,
    /// Width and height of notes area at last render
    pub(crate) size:       Measure<Tui>,
}

#[derive(Copy, Clone, Debug)]
pub enum PhraseEditMode {
    Note,
    Scroll,
}

pub trait PhraseViewMode: Debug + Send + Sync {
    fn show (&mut self, phrase: Option<&Phrase>, note_len: usize);
    fn time_zoom (&self) -> Option<usize>;
    fn set_time_zoom (&mut self, time_zoom: Option<usize>);
    fn buffer_width (&self, phrase: &Phrase) -> usize;
    fn buffer_height (&self, phrase: &Phrase) -> usize;
    fn render_keys (&self,
        to: &mut TuiOutput, color: Color, point: Option<usize>, range: (usize, usize));
    fn render_notes (&self,
        to: &mut TuiOutput, time_start: usize, note_hi: usize);
    fn render_cursor (
        &self,
        to: &mut TuiOutput,
        time_point: usize,
        time_start: usize,
        note_point: usize,
        note_len:   usize,
        note_hi:    usize,
        note_lo:    usize,
    );
}

impl std::fmt::Debug for PhraseEditorModel {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("PhraseEditorModel")
            .field("note_axis", &format!("{} {}",
                self.note_lo.load(Ordering::Relaxed),
                self.note_point.load(Ordering::Relaxed),
            ))
            .field("time_axis", &format!("{} {}",
                self.time_start.load(Ordering::Relaxed),
                self.time_point.load(Ordering::Relaxed),
            ))
            .finish()
    }
}

impl Default for PhraseEditorModel {
    fn default () -> Self {
        Self {
            phrase:     None,
            note_len:   24,
            notes_in:   RwLock::new([false;128]).into(),
            notes_out:  RwLock::new([false;128]).into(),
            now:        Pulse::default().into(),
            size:       Measure::new(),
            edit_mode:  PhraseEditMode::Scroll,
            note_lo:    0.into(),
            note_point: 0.into(),
            time_start: 0.into(),
            time_point: 0.into(),
            view_mode:  Box::new(PianoHorizontal {
                buffer:    Default::default(),
                time_zoom: Some(24),
                note_zoom: PhraseViewNoteZoom::N(1)
            }),
        }
    }
}

impl PhraseEditorModel {
    /// Put note at current position
    pub fn put_note (&mut self) {
        if let Some(phrase) = &self.phrase {
            let time = self.time_point.load(Ordering::Relaxed);
            let note = self.note_point.load(Ordering::Relaxed);
            let mut phrase = phrase.write().unwrap();
            let key: u7 = u7::from(note as u8);
            let vel: u7 = 100.into();
            let start = time;
            let end   = (start + self.note_len) % phrase.length;
            phrase.notes[time].push(MidiMessage::NoteOn { key, vel });
            phrase.notes[end].push(MidiMessage::NoteOff { key, vel });
            self.view_mode.show(Some(&phrase), self.note_len);
        }
    }
    /// Move time cursor forward by current note length
    pub fn time_cursor_advance (&self) {
        let point   = self.time_point.load(Ordering::Relaxed);
        let length  = self.phrase.as_ref().map(|p|p.read().unwrap().length).unwrap_or(1);
        let forward = |time|(time + self.note_len) % length;
        self.time_point.store(forward(point), Ordering::Relaxed);
    }
    /// Select which pattern to display. This pre-renders it to the buffer at full resolution.
    pub fn show_phrase (&mut self, phrase: Option<Arc<RwLock<Phrase>>>) {
        if phrase.is_some() {
            self.phrase = phrase;
            let phrase = &*self.phrase.as_ref().unwrap().read().unwrap();
            self.view_mode.show(Some(&phrase), self.note_len);
        } else {
            self.view_mode.show(None, self.note_len);
            self.phrase = None;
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
    SetTimeZoom(Option<usize>),
    Show(Option<Arc<RwLock<Phrase>>>),
    SetEditMode(PhraseEditMode),
    ToggleDirection,
}

impl InputToCommand<Tui, PhraseEditorModel> for PhraseCommand {
    fn input_to_command (state: &PhraseEditorModel, from: &TuiInput) -> Option<Self> {
        use PhraseCommand::*;
        use KeyCode::{Char, Esc, Up, Down, PageUp, PageDown, Left, Right};
        let note_lo    = state.note_lo.load(Ordering::Relaxed);
        let note_point = state.note_point.load(Ordering::Relaxed);
        let time_start = state.time_start.load(Ordering::Relaxed);
        let time_point = state.time_point.load(Ordering::Relaxed);
        let time_zoom  = state.view_mode.time_zoom();
        let length     = state.phrase.as_ref().map(|p|p.read().unwrap().length).unwrap_or(1);
        let note_len   = state.note_len;
        Some(match from.event() {
            key!(Char('`')) => ToggleDirection,
            key!(Esc)       => SetEditMode(PhraseEditMode::Scroll),
            key!(Char('z')) => SetTimeZoom(None),
            key!(Char('-')) => SetTimeZoom(time_zoom.map(next_note_length)),
            key!(Char('_')) => SetTimeZoom(time_zoom.map(next_note_length)),
            key!(Char('=')) => SetTimeZoom(time_zoom.map(prev_note_length)),
            key!(Char('+')) => SetTimeZoom(time_zoom.map(prev_note_length)),
            key!(Char('a')) => AppendNote,
            key!(Char('s')) => PutNote,
            // TODO: no triplet/dotted
            key!(Char(',')) => SetNoteLength(prev_note_length(state.note_len)),
            key!(Char('.')) => SetNoteLength(next_note_length(state.note_len)),
            // TODO: with triplet/dotted
            key!(Char('<')) => SetNoteLength(prev_note_length(state.note_len)),
            key!(Char('>')) => SetNoteLength(next_note_length(state.note_len)),
            // TODO: '/' set triplet, '?' set dotted
            _ => match state.edit_mode {
                PhraseEditMode::Scroll => match from.event() {
                    key!(Char('e')) => SetEditMode(PhraseEditMode::Note),

                    key!(Up)        => SetNoteScroll(note_lo + 1),
                    key!(Down)      => SetNoteScroll(note_lo.saturating_sub(1)),
                    key!(PageUp)    => SetNoteScroll(note_lo + 3),
                    key!(PageDown)  => SetNoteScroll(note_lo.saturating_sub(3)),

                    key!(Left)        => SetTimeScroll(time_start.saturating_sub(note_len)),
                    key!(Right)       => SetTimeScroll(time_start + note_len),
                    key!(Shift-Left)  => SetTimeScroll(time_point.saturating_sub(time_zoom.unwrap())),
                    key!(Shift-Right) => SetTimeScroll((time_point + time_zoom.unwrap()) % length),
                    _ => return None
                },
                PhraseEditMode::Note => match from.event() {
                    key!(Char('e'))      => SetEditMode(PhraseEditMode::Scroll),

                    key!(Up)             => SetNoteCursor(note_point + 1),
                    key!(Down)           => SetNoteCursor(note_point.saturating_sub(1)),
                    key!(PageUp)         => SetNoteCursor(note_point + 3),
                    key!(PageDown)       => SetNoteCursor(note_point.saturating_sub(3)),

                    key!(Shift-Up)       => SetNoteScroll(note_lo + 1),
                    key!(Shift-Down)     => SetNoteScroll(note_lo.saturating_sub(1)),
                    key!(Shift-PageUp)   => SetNoteScroll(note_point + 3),
                    key!(Shift-PageDown) => SetNoteScroll(note_point.saturating_sub(3)),

                    key!(Left)        => SetTimeCursor(time_point.saturating_sub(note_len)),
                    key!(Right)       => SetTimeCursor((time_point + note_len) % length),

                    key!(Shift-Left)  => SetTimeCursor(time_point.saturating_sub(time_zoom.unwrap())),
                    key!(Shift-Right) => SetTimeCursor((time_point + time_zoom.unwrap()) % length),

                    _ => return None
                },
            }
        })
    }
}

impl Command<PhraseEditorModel> for PhraseCommand {
    fn execute (self, state: &mut PhraseEditorModel) -> Perhaps<Self> {
        use PhraseCommand::*;
        match self {
            Show(phrase)        => { state.show_phrase(phrase); },
            SetEditMode(mode)   => { state.edit_mode = mode; }
            PutNote             => { state.put_note(); },
            AppendNote          => { state.put_note();
                                     state.time_cursor_advance(); },
            SetTimeZoom(zoom)   => { state.view_mode.set_time_zoom(zoom);
                                     state.show_phrase(state.phrase.clone()); },
            SetTimeScroll(time) => { state.time_start.store(time, Ordering::Relaxed); },
            SetTimeCursor(time) => { state.time_point.store(time, Ordering::Relaxed); },
            SetNoteLength(time) => { state.note_len = time; },
            SetNoteScroll(note) => { state.note_lo.store(note, Ordering::Relaxed); },
            SetNoteCursor(note) => {
                let note  = 127.min(note);
                let start = state.note_lo.load(Ordering::Relaxed);
                state.note_point.store(note, Ordering::Relaxed);
                if note < start {
                    state.note_lo.store(note, Ordering::Relaxed);
                }
            },

            _ => todo!("{:?}", self)
        }
        Ok(None)
    }
}

pub struct PhraseView<'a> {
    note_point: usize,
    note_range: (usize, usize),
    time_start: usize,
    time_point: usize,
    note_len:   usize,
    phrase:     &'a Option<Arc<RwLock<Phrase>>>,
    view_mode:  &'a Box<dyn PhraseViewMode>,
    now:        &'a Arc<Pulse>,
    size:       &'a Measure<Tui>,
    focused:    bool,
    entered:    bool,
}

render!(|self: PhraseView<'a>|{
    let bg = if self.focused { TuiTheme::g(32) } else { Color::Reset };
    let fg = self.phrase.as_ref()
        .map(|p|p.read().unwrap().color.clone())
        .unwrap_or(ItemPalette::from(ItemColor::from(TuiTheme::g(64))));
    Tui::bg(bg, Tui::split_up(false, 2,
        Tui::bg(fg.dark.rgb, lay!([
            PhraseTimeline(&self, fg),
            PhraseViewStats(&self, fg),
        ])),
        Split::right(false, 5, PhraseKeys(&self, fg), lay!([
            PhraseNotes(&self, fg),
            PhraseCursor(&self),
        ])),
    ))
});

impl<'a, T: HasEditor> From<&'a T> for PhraseView<'a> {
    fn from (state: &'a T) -> Self {
        let editor = state.editor();
        let height = editor.size.h();
        let note_point = editor.note_point.load(Ordering::Relaxed);
        let mut note_lo = editor.note_lo.load(Ordering::Relaxed);
        let mut note_hi = 127.min((note_lo + height).saturating_sub(2));
        if note_point > note_hi {
            note_lo += note_point - note_hi;
            note_hi = note_point;
            editor.note_lo.store(note_lo, Ordering::Relaxed);
        }
        Self {
            note_point,
            note_range: (note_lo, note_hi),
            time_start: editor.time_start.load(Ordering::Relaxed),
            time_point: editor.time_point.load(Ordering::Relaxed),
            note_len:   editor.note_len,
            phrase:     &editor.phrase,
            view_mode:  &editor.view_mode,
            size:       &editor.size,
            now:        &editor.now,
            focused:    state.editor_focused(),
            entered:    state.editor_entered(),
        }
    }
}

pub struct PhraseTimeline<'a>(&'a PhraseView<'a>, ItemPalette);
render!(|self: PhraseTimeline<'a>|Tui::fg(TuiTheme::g(224), Tui::push_x(5, format!("|000.00.00"))));

pub struct PhraseViewStats<'a>(&'a PhraseView<'a>, ItemPalette);
render!(|self: PhraseViewStats<'a>|{
    let color = self.1.dark.rgb;//if self.0.focused{self.1.light.rgb}else{self.1.dark.rgb};
    row!([
        Tui::bg(color, Tui::fg(TuiTheme::g(224), format!(
            " {} | Note: {} ({}) | {} ",
            self.0.size.format(),
            self.0.note_point,
            to_note_name(self.0.note_point),
            pulses_to_name(self.0.note_len),
        ))),
        {
            let mut upper_right = format!("[{}]", if self.0.entered {"■"} else {" "});
            if let Some(phrase) = self.0.phrase {
                upper_right = format!(
                    " Time: {}/{} {} {upper_right} ",
                    self.0.time_point,
                    phrase.read().unwrap().length,
                    pulses_to_name(self.0.view_mode.time_zoom().unwrap()),
                )
            };
            Tui::bg(color, Tui::fg(TuiTheme::g(224), upper_right))
        }
    ])
});

struct PhraseKeys<'a>(&'a PhraseView<'a>, ItemPalette);
render!(|self: PhraseKeys<'a>|{
    let layout = |to:[u16;2]|Ok(Some(to.clip_w(5)));
    Tui::fill_xy(Widget::new(layout, |to: &mut TuiOutput|Ok(
        self.0.view_mode.render_keys(to, self.1.light.rgb, Some(self.0.note_point), self.0.note_range)
    )))
});

struct PhraseNotes<'a>(&'a PhraseView<'a>, ItemPalette);
render!(|self: PhraseNotes<'a>|Tui::fill_xy(render(|to: &mut TuiOutput|{
    self.0.size.set_wh(to.area.w(), to.area.h() as usize);
    Ok(self.0.view_mode.render_notes(to, self.0.time_start, self.0.note_range.1))
})));

struct PhraseCursor<'a>(&'a PhraseView<'a>);
render!(|self: PhraseCursor<'a>|Tui::fill_xy(render(|to: &mut TuiOutput|Ok(
    self.0.view_mode.render_cursor(
        to,
        self.0.time_point,
        self.0.time_start,
        self.0.note_point,
        self.0.note_len,
        self.0.note_range.1,
        self.0.note_range.0,
    )
))));
