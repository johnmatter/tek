use crate::*;

pub trait HasEditor {
    fn editor (&self) -> &PhraseEditorModel;
    fn editor_focused (&self) -> bool;
    fn editor_entered (&self) -> bool;
}

/// Contains state for viewing and editing a phrase
pub struct PhraseEditorModel {
    /// Phrase being played
    pub(crate) phrase:    Option<Arc<RwLock<Phrase>>>,
    /// Length of note that will be inserted, in pulses
    pub(crate) note_len:  usize,
    /// Notes currently held at input
    pub(crate) notes_in:  Arc<RwLock<[bool; 128]>>,
    /// Notes currently held at output
    pub(crate) notes_out: Arc<RwLock<[bool; 128]>>,
    /// Current position of global playhead
    pub(crate) now:       Arc<Pulse>,
    /// Width and height of notes area at last render
    pub(crate) size:      Measure<Tui>,

    pub(crate) note_lo:    AtomicUsize,
    pub(crate) note_point: AtomicUsize,

    pub(crate) time_start: AtomicUsize,
    pub(crate) time_point: AtomicUsize,

    pub(crate) edit_mode: PhraseEditMode,
    pub(crate) view_mode: Box<dyn PhraseViewMode + Send + Sync>,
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
                time_zoom: 24,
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

pub struct PhraseView<'a> {
    note_point: usize,
    note_range: (usize, usize),
    time_start: usize,
    time_point: usize,
    note_len:   usize,
    phrase:     &'a Option<Arc<RwLock<Phrase>>>,
    view_mode:  &'a Box<dyn PhraseViewMode + Send + Sync>,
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
    Tui::bg(bg, lay!([
        PhraseTimeline(&self, fg),
        PhraseViewNotes(&self, fg),
        PhraseViewCursor(&self),
        PhraseViewKeys(&self, fg),
        PhraseViewStats(&self, fg),
        //Measure::debug(),
    ]))
});
impl<'a, T: HasEditor> From<&'a T> for PhraseView<'a> {
    fn from (state: &'a T) -> Self {
        let editor = state.editor();
        let height = editor.size.h();
        let note_point = editor.note_point.load(Ordering::Relaxed);
        let mut note_lo = editor.note_lo.load(Ordering::Relaxed);
        //if note_point < note_lo {
            //note_lo = note_point;
            //editor.note_lo.store(note_lo, Ordering::Relaxed);
        //}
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
    let title_color = if self.0.focused{self.1.light.rgb}else{self.1.dark.rgb};
    lay!([
        Tui::at_sw({
            let mut lower_right = format!(" {} ", self.0.size.format());
            if self.0.focused && self.0.entered {
                lower_right = format!(
                    "Note: {} ({}) {} {lower_right}",
                    self.0.note_point,
                    to_note_name(self.0.note_point),
                    pulses_to_name(self.0.note_len),
                );
            }
            Tui::bg(title_color, Tui::fg(TuiTheme::g(224), lower_right))
        }),
        Tui::fill_xy(Tui::at_se({
            let mut upper_right = format!("[{}]", if self.0.entered {"■"} else {" "});
            if let Some(phrase) = self.0.phrase {
                upper_right = format!(
                    "Time: {}/{} {} {upper_right}",
                    self.0.time_point,
                    phrase.read().unwrap().length,
                    pulses_to_name(self.0.view_mode.time_zoom()),
                )
            };
            Tui::pull_x(1, Tui::bg(title_color, Tui::fg(TuiTheme::g(224), upper_right)))
        })),
    ])
});

struct PhraseViewKeys<'a>(&'a PhraseView<'a>, ItemPalette);
render!(|self: PhraseViewKeys<'a>|{
    let layout = |to:[u16;2]|Ok(Some(to.clip_w(5)));
    Tui::fill_xy(Widget::new(layout, |to: &mut TuiOutput|Ok(
        self.0.view_mode.render_keys(to, self.1.dark.rgb, Some(self.0.note_point), self.0.note_range)
    )))
});

struct PhraseViewNotes<'a>(&'a PhraseView<'a>, ItemPalette);
render!(|self: PhraseViewNotes<'a>|Tui::fill_xy(render(|to: &mut TuiOutput|{
    self.0.size.set_wh(to.area.w(), to.area.h() as usize);
    Ok(self.0.view_mode.render_notes(to, self.0.time_start, self.0.note_range.1))
})));

struct PhraseViewCursor<'a>(&'a PhraseView<'a>);
render!(|self: PhraseViewCursor<'a>|Tui::fill_xy(render(|to: &mut TuiOutput|Ok(
    self.0.view_mode.render_cursor(
        to,
        self.0.time_point,
        self.0.time_start,
        self.0.view_mode.time_zoom(),
        self.0.note_point,
        self.0.note_len,
        self.0.note_range.1,
        self.0.note_range.0,
    )
))));

#[derive(Copy, Clone, Debug)]
pub enum PhraseEditMode {
    Note,
    Scroll,
}

pub trait PhraseViewMode {
    fn show (&mut self, phrase: Option<&Phrase>, note_len: usize);
    fn time_zoom (&self) -> usize;
    fn set_time_zoom (&mut self, time_zoom: usize);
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
        time_zoom:  usize,
        note_point: usize,
        note_len:   usize,
        note_hi:    usize,
        note_lo:    usize,
    );
}

pub struct PianoHorizontal {
    time_zoom: usize,
    note_zoom: PhraseViewNoteZoom,
    buffer:    BigBuffer,
}

#[derive(Copy, Clone, Debug)]
pub enum PhraseViewNoteZoom {
    N(usize),
    Half,
    Octant,
}

impl PhraseViewMode for PianoHorizontal {
    fn time_zoom (&self) -> usize {
        self.time_zoom
    }
    fn set_time_zoom (&mut self, time_zoom: usize) {
        self.time_zoom = time_zoom
    }
    fn show (&mut self, phrase: Option<&Phrase>, note_len: usize) {
        if let Some(phrase) = phrase {
            self.buffer = BigBuffer::new(self.buffer_width(phrase), self.buffer_height(phrase));
            draw_piano_horizontal(&mut self.buffer, phrase, self.time_zoom, note_len);
        } else {
            self.buffer = Default::default();
        }
    }
    fn buffer_width (&self, phrase: &Phrase) -> usize {
        phrase.length / self.time_zoom
    }
    /// Determine the required height to render the phrase.
    fn buffer_height (&self, phrase: &Phrase) -> usize {
        match self.note_zoom {
            PhraseViewNoteZoom::Half => 64,
            PhraseViewNoteZoom::N(n) => 128*n,
            _ => unimplemented!()
        }
    }
    fn render_notes (
        &self,
        target: &mut TuiOutput,
        time_start: usize,
        note_hi:    usize,
    ) {
        let [x0, y0, w, h] = target.area().xywh();
        let source = &self.buffer;
        let target = &mut target.buffer;
        for (x, target_x) in (x0..x0+w).enumerate() {

            for (y, target_y) in (y0..y0+h).enumerate() {

                if y > note_hi {
                    break
                }

                let source_x = time_start + x;
                let source_y = note_hi - y;

                // TODO: enable loop rollover:
                //let source_x = (time_start + x) % source.width.max(1);
                //let source_y = (note_hi    - y) % source.height.max(1);
                if source_x < source.width && source_y < source.height {
                    let target_cell = target.get_mut(target_x, target_y);
                    if let Some(source_cell) = source.get(source_x, source_y) {
                        *target_cell = source_cell.clone();
                    }
                }

            }

        }
    }
    fn render_keys (
        &self,
        to: &mut TuiOutput,
        color: Color,
        point: Option<usize>,
        (note_lo, note_hi): (usize, usize)
    ) {
        let [x, y0, _, _] = to.area().xywh();
        let key_style  = Some(Style::default().fg(Color::Rgb(192, 192, 192)).bg(Color::Rgb(0, 0, 0)));
        let note_off_style = Some(Style::default().fg(TuiTheme::g(160)));
        let note_on_style  = Some(Style::default().fg(TuiTheme::g(255)).bg(color).bold());
        for (y, note) in (note_lo..=note_hi).rev().enumerate().map(|(y, n)|(y0 + y as u16, n)) {
            let key = match note % 12 {
                11 => "████▌",
                10 => "     ",
                9  => "████▌",
                8  => "     ",
                7  => "████▌",
                6  => "     ",
                5  => "████▌",
                4  => "████▌",
                3  => "     ",
                2  => "████▌",
                1  => "     ",
                0  => "████▌",
                _  => unreachable!(),
            };
            to.blit(&key, x, y, key_style);
            
            if Some(note) == point {
                to.blit(&format!("{:<5}", to_note_name(note)), x, y, note_on_style)
            } else {
                to.blit(&to_note_name(note), x, y, note_off_style)
            };
        }
    }
    fn render_cursor (
        &self,
        to: &mut TuiOutput,
        time_point: usize,
        time_start: usize,
        time_zoom:  usize,
        note_point: usize,
        note_len:   usize,
        note_hi:    usize,
        note_lo:    usize,
    ) {
        let [x0, y0, w, _] = to.area().xywh();
        let style = Some(Style::default().fg(Color::Rgb(0,255,0)));
        for (y, note) in (note_lo..=note_hi).rev().enumerate() {
            if note == note_point {
                for x in 0..w {
                    let time_1 = time_start + x as usize * time_zoom;
                    let time_2 = time_1 + time_zoom;
                    if time_1 <= time_point && time_point < time_2 {
                        to.blit(&"█", x0 + x as u16, y0 + y as u16, style);
                        let tail = note_len as u16 / time_zoom as u16;
                        for x_tail in (x0 + x + 1)..(x0 + x + tail) {
                            to.blit(&"▄", x_tail, y0 + y as u16, style);
                        }
                        break
                    }
                }
                break
            }
        }
    }
}

fn draw_piano_horizontal_bg (
    target: &mut BigBuffer,
    phrase: &Phrase,
    time_zoom: usize,
    note_len:  usize,
) {
    for (y, note) in (0..127).rev().enumerate() {
        for (x, time) in (0..target.width).map(|x|(x, x*time_zoom)) {
            let cell = target.get_mut(x, y).unwrap();
            //cell.set_fg(Color::Rgb(48, 55, 45));
            cell.set_fg(phrase.color.dark.rgb);
            cell.set_char(if time % 384 == 0 {
                '│'
            } else if time % 96 == 0 {
                '╎'
            } else if time % note_len == 0 {
                '┊'
            } else if (127 - note) % 12 == 1 {
                '='
            } else {
                '·'
            });
        }
    }
}

fn draw_piano_horizontal_fg (
    target:    &mut BigBuffer,
    phrase:    &Phrase,
    time_zoom: usize,
) {
    let style = Style::default().fg(phrase.color.light.rgb);//.bg(Color::Rgb(0, 0, 0));
    let mut notes_on = [false;128];
    for (x, time_start) in (0..phrase.length).step_by(time_zoom).enumerate() {

        for (y, note) in (0..127).rev().enumerate() {
            let cell = target.get_mut(x, note).unwrap();
            if notes_on[note] {
                cell.set_char('▄');
                cell.set_style(style);
            }
        }

        let time_end = time_start + time_zoom;
        for time in time_start..time_end {
            for event in phrase.notes[time].iter() {
                match event {
                    MidiMessage::NoteOn { key, .. } => {
                        let note = key.as_int() as usize;
                        let cell = target.get_mut(x, note).unwrap();
                        cell.set_char('█');
                        cell.set_style(style);
                        notes_on[note] = true
                    },
                    MidiMessage::NoteOff { key, .. } => {
                        notes_on[key.as_int() as usize] = false
                    },
                    _ => {}
                }
            }
        }

    }
}

/// Draw the piano roll using full blocks on note on and half blocks on legato: █▄ █▄ █▄
fn draw_piano_horizontal (
    target:    &mut BigBuffer,
    phrase:    &Phrase,
    time_zoom: usize,
    note_len:  usize,
) {
    let color = phrase.color.light.rgb;
    let style = Style::default().fg(color);//.bg(Color::Rgb(0, 0, 0));
    for (y, note) in (0..127).rev().enumerate() {
        for (x, time) in (0..target.width).map(|x|(x, x*time_zoom)) {
            let cell = target.get_mut(x, y).unwrap();
            //cell.set_fg(Color::Rgb(48, 55, 45));
            cell.set_fg(phrase.color.dark.rgb);
            cell.set_char(if time % 384 == 0 {
                '│'
            } else if time % 96 == 0 {
                '╎'
            } else if time % note_len == 0 {
                '┊'
            } else if (127 - note) % 12 == 1 {
                '='
            } else {
                '·'
            });
        }
    }
    let mut notes_on = [false;128];
    for (x, time_start) in (0..phrase.length).step_by(time_zoom).enumerate() {
        let time_end = time_start + time_zoom;
        for (y, note) in (0..127).rev().enumerate() {
            let cell = target.get_mut(x, note).unwrap();
            if notes_on[note] {
                cell.set_char('▄');
                cell.set_style(style);
            }
        }
        for time in time_start..time_end {
            for event in phrase.notes[time].iter() {
                match event {
                    MidiMessage::NoteOn { key, .. } => {
                        let note = key.as_int() as usize;
                        let cell = target.get_mut(x, note).unwrap();
                        cell.set_char('█');
                        cell.set_style(style);
                        notes_on[note] = true
                    },
                    MidiMessage::NoteOff { key, .. } => {
                        notes_on[key.as_int() as usize] = false
                    },
                    _ => {}
                }
            }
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
            key!(Char('-')) => SetTimeZoom(next_note_length(time_zoom)),
            key!(Char('_')) => SetTimeZoom(next_note_length(time_zoom)),
            key!(Char('=')) => SetTimeZoom(prev_note_length(time_zoom)),
            key!(Char('+')) => SetTimeZoom(prev_note_length(time_zoom)),
            key!(Char('a')) => AppendNote,
            key!(Char('s')) => PutNote,
            // TODO: no triplet/dotted
            key!(Char(',')) => SetNoteLength(prev_note_length(state.note_len)),
            key!(Char('.')) => SetNoteLength(next_note_length(state.note_len)),
            // TODO: with triplet/dotted
            key!(Char('<')) => SetNoteLength(prev_note_length(state.note_len)),
            key!(Char('>')) => SetNoteLength(next_note_length(state.note_len)),
            _ => match state.edit_mode {
                PhraseEditMode::Scroll => match from.event() {
                    key!(Char('e')) => SetEditMode(PhraseEditMode::Note),
                    key!(Up)        => SetNoteScroll(note_lo + 1),
                    key!(Down)      => SetNoteScroll(note_lo.saturating_sub(1)),
                    key!(PageUp)    => SetNoteScroll(note_lo + 3),
                    key!(PageDown)  => SetNoteScroll(note_lo.saturating_sub(3)),
                    key!(Left)      => SetTimeScroll(time_start.saturating_sub(time_zoom)),
                    key!(Right)     => SetTimeScroll(time_start + time_zoom),
                    _ => return None
                },
                PhraseEditMode::Note => match from.event() {
                    key!(Char('e'))   => SetEditMode(PhraseEditMode::Scroll),
                    key!(Up)          => SetNoteCursor(note_point + 1),
                    key!(Down)        => SetNoteCursor(note_point.saturating_sub(1)),
                    key!(PageUp)      => SetNoteCursor(note_point + 3),
                    key!(PageDown)    => SetNoteCursor(note_point.saturating_sub(3)),
                    key!(Left)        => SetTimeCursor(time_point.saturating_sub(note_len)),
                    key!(Right)       => SetTimeCursor((time_point + note_len) % length),
                    key!(Shift-Left)  => SetTimeCursor(time_point.saturating_sub(time_zoom)),
                    key!(Shift-Right) => SetTimeCursor((time_point + time_zoom) % length),
                    _ => return None
                },
            }
        })
    }
}

impl Command<PhraseEditorModel> for PhraseCommand {
    fn execute (self, state: &mut PhraseEditorModel) -> Perhaps<Self> {
        use PhraseCommand::*;
        Ok(match self {
            Show(phrase) => {
                state.show_phrase(phrase);
                None
            },
            ToggleDirection => {
                todo!()
            },
            SetEditMode(mode) => {
                state.edit_mode = mode;
                None
            }
            AppendNote => {
                state.put_note();
                state.time_cursor_advance();
                None
            },
            PutNote => {
                state.put_note();
                None
            },
            SetTimeCursor(time) => {
                state.time_point.store(time, Ordering::Relaxed);
                None
            },
            SetTimeScroll(time) => {
                state.time_start.store(time, Ordering::Relaxed);
                None
            },
            SetTimeZoom(zoom)   => {
                state.view_mode.set_time_zoom(zoom);
                state.show_phrase(state.phrase.clone());
                None
            },
            SetNoteScroll(note) => {
                state.note_lo.store(note, Ordering::Relaxed);
                None
            },
            SetNoteLength(time) => {
                state.note_len = time;
                None
            },
            SetNoteCursor(note) => {
                let note  = 127.min(note);
                let start = state.note_lo.load(Ordering::Relaxed);
                state.note_point.store(note, Ordering::Relaxed);
                if note < start {
                    state.note_lo.store(note, Ordering::Relaxed);
                }
                None
            },
        })
    }
}
