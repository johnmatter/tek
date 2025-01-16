use crate::*;
use self::MidiEditCommand::*;
use KeyCode::*;
pub trait HasEditor {
    fn editor (&self) -> &Option<MidiEditor>;
    fn editor_mut (&mut self) -> &Option<MidiEditor>;
    fn is_editing (&self) -> bool { true }
    fn editor_w (&self) -> usize { 0 }
    fn editor_h (&self) -> usize { 0 }
}
#[macro_export] macro_rules! has_editor {
    (|$self:ident: $Struct:ident|{
        editor     = $e0:expr;
        editor_w   = $e1:expr;
        editor_h   = $e2:expr;
        is_editing = $e3:expr;
    }) => {
        impl HasEditor for $Struct {
            fn editor (&$self) -> &Option<MidiEditor> { &$e0 }
            fn editor_mut (&mut $self) -> &Option<MidiEditor> { &mut $e0 }
            fn editor_w (&$self) -> usize { $e1 }
            fn editor_h (&$self) -> usize { $e2 }
            fn is_editing (&$self) -> bool { $e3 }
        }
    };
    (|$self:ident:$Struct:ident$(<$($L:lifetime),*$($T:ident$(:$U:path)?),*>)?|$cb:expr) => {
        impl $(<$($L),*$($T $(: $U)?),*>)? HasEditor for $Struct $(<$($L),*$($T),*>)? {
            fn editor (&$self) -> &MidiEditor { &$cb }
        }
    };
}
/// Contains state for viewing and editing a clip
pub struct MidiEditor {
    pub mode: PianoHorizontal,
    pub size: Measure<TuiOut>,
}
has_size!(<TuiOut>|self: MidiEditor|&self.size);
content!(TuiOut: |self: MidiEditor| {
    self.autoscroll();
    //self.autozoom();
    self.size.of(&self.mode)
});
from!(|clip: &Arc<RwLock<MidiClip>>|MidiEditor = {
    let model = Self::from(Some(clip.clone()));
    model.redraw();
    model
});
from!(|clip: Option<Arc<RwLock<MidiClip>>>|MidiEditor = {
    let mut model = Self::default();
    *model.clip_mut() = clip;
    model.redraw();
    model
});
edn_provide!(bool: |self: MidiEditor| {
    ":true"  => true,
    ":false" => false
});
edn_provide!(usize: |self: MidiEditor| {
    ":note-length"    => self.note_len(),

    ":note-pos"       => self.note_point(),
    ":note-pos-next"  => self.note_point() + 1,
    ":note-pos-prev"  => self.note_point().saturating_sub(1),

    ":time-pos"       => self.time_point(),
    ":time-pos-next"  => self.time_point() + self.time_zoom().get(),
    ":time-pos-prev"  => self.time_point().saturating_sub(self.time_zoom().get()),

    ":time-zoom"      => self.time_zoom().get(),
});
impl std::fmt::Debug for MidiEditor {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("MidiEditor")
            .field("mode", &self.mode)
            .finish()
    }
}
impl Default for MidiEditor {
    fn default () -> Self {
        Self {
            mode: PianoHorizontal::new(None),
            size: Measure::new(),
        }
    }
}
impl MidiEditor {
    pub fn clip_length (&self) -> usize {
        self.clip().as_ref().map(|p|p.read().unwrap().length).unwrap_or(1)
    }
    /// Put note at current position
    pub fn put_note (&mut self, advance: bool) {
        let mut redraw = false;
        if let Some(clip) = self.clip() {
            let mut clip = clip.write().unwrap();
            let note_start = self.time_point();
            let note_point = self.note_point();
            let note_len   = self.note_len();
            let note_end   = note_start + (note_len.saturating_sub(1));
            let key: u7    = u7::from(note_point as u8);
            let vel: u7    = 100.into();
            let length     = clip.length;
            let note_end   = note_end % length;
            let note_on = MidiMessage::NoteOn { key, vel };
            if !clip.notes[note_start].iter().any(|msg|*msg == note_on) {
                clip.notes[note_start].push(note_on);
            }
            let note_off = MidiMessage::NoteOff { key, vel };
            if !clip.notes[note_end].iter().any(|msg|*msg == note_off) {
                clip.notes[note_end].push(note_off);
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
impl TimeRange for MidiEditor {
    fn time_len   (&self) -> &AtomicUsize { self.mode.time_len()   }
    fn time_zoom  (&self) -> &AtomicUsize { self.mode.time_zoom()  }
    fn time_lock  (&self) -> &AtomicBool  { self.mode.time_lock()  }
    fn time_start (&self) -> &AtomicUsize { self.mode.time_start() }
    fn time_axis  (&self) -> &AtomicUsize { self.mode.time_axis()  }
}
impl NoteRange for MidiEditor {
    fn note_lo    (&self) -> &AtomicUsize { self.mode.note_lo()    }
    fn note_axis  (&self) -> &AtomicUsize { self.mode.note_axis()  }
}
impl NotePoint for MidiEditor {
    fn note_len       (&self) -> usize  { self.mode.note_len() }
    fn set_note_len   (&self, x: usize) { self.mode.set_note_len(x) }
    fn note_point     (&self) -> usize  { self.mode.note_point() }
    fn set_note_point (&self, x: usize) { self.mode.set_note_point(x) }
}
impl TimePoint for MidiEditor {
    fn time_point     (&self) -> usize  { self.mode.time_point() }
    fn set_time_point (&self, x: usize) { self.mode.set_time_point(x) }
}
impl MidiViewer for MidiEditor {
    fn buffer_size (&self, clip: &MidiClip) -> (usize, usize) { self.mode.buffer_size(clip) }
    fn redraw (&self) { self.mode.redraw() }
    fn clip (&self) -> &Option<Arc<RwLock<MidiClip>>> { self.mode.clip() }
    fn clip_mut (&mut self) -> &mut Option<Arc<RwLock<MidiClip>>> { self.mode.clip_mut() }
    fn set_clip (&mut self, p: Option<&Arc<RwLock<MidiClip>>>) { self.mode.set_clip(p) }
}
impl MidiEditor {
    pub fn clip_status (&self) -> impl Content<TuiOut> + '_ {
        let (color, name, length, looped) = if let Some(clip) = self.clip().as_ref().map(|p|p.read().unwrap()) {
            (clip.color, clip.name.clone(), clip.length, clip.looped)
        } else {
            (ItemPalette::from(TuiTheme::g(64)), String::new().into(), 0, false)
        };
        row!(
            FieldV(color, "Edit", format!("{name} ({length})")),
            FieldV(color, "Loop", looped.to_string())
        )
    }
    pub fn edit_status (&self) -> impl Content<TuiOut> + '_ {
        let (color, length) = if let Some(clip) = self.clip().as_ref().map(|p|p.read().unwrap()) {
            (clip.color, clip.length)
        } else {
            (ItemPalette::from(TuiTheme::g(64)), 0)
        };
        let time_point = self.time_point();
        let time_zoom  = self.time_zoom().get();
        let time_lock  = if self.time_lock().get() { "[lock]" } else { "      " };
        let note_point = format!("{:>3}", self.note_point());
        let note_name  = format!("{:4}",  Note::pitch_to_name(self.note_point()));
        let note_len   = format!("{:>4}", self.note_len());
        Bsp::e(
            FieldV(color, "Time", format!("{length}/{time_zoom}+{time_point} {time_lock}")),
            FieldV(color, "Note", format!("{note_name} {note_point} {note_len}")),
        )
    }
}
edn_command!(MidiEditCommand: |state: MidiEditor| {
    ("note/put"  [a: bool]  Self::PutNote)
    ("note/del"  [a: bool]  Self::PutNote)
    ("note/pos"  [a: usize] Self::SetNoteCursor(a.expect("no note cursor")))
    ("note/len"  [a: usize] Self::SetNoteLength(a.expect("no note length")))
    ("time/pos"  [a: usize] Self::SetTimeCursor(a.expect("no time cursor")))
    ("time/zoom" [a: usize] Self::SetTimeZoom(a.expect("no time zoom")))
    ("time/lock" [a: bool]  Self::SetTimeLock(a.expect("no time lock")))
});
//impl EdnCommand<MidiEditor> for MidiEditCommand {
    //fn from_edn <'a> (state: &MidiEditor, head: &EdnItem<&str>, tail: &'a [EdnItem<String>]) -> Self {
        //use EdnItem::*;
        //match (head, tail) {
            //(Key("note/put"),   [a]) => Self::PutNote,
            //(Key("note/del"),   [a]) => Self::AppendNote,
            //(Key("note/dur"),   [a]) => Self::AppendNote,
            //(Key("note/range"), [a]) => Self::AppendNote,
            //(Key("note/pos"),   [a]) => Self::AppendNote,
            //(Key("time/pos"),   [a]) => Self::AppendNote,
            //(Key("time/zoom"),  [a]) => Self::AppendNote,
            //(Key("time/lock"),  [a]) => Self::AppendNote,
            //_ => todo!()
        //}
    //}
//}
#[derive(Clone, Debug)] pub enum MidiEditCommand {
    // TODO: 1-9 seek markers that by default start every 8th of the clip
    AppendNote,
    PutNote,
    SetNoteCursor(usize),
    SetNoteLength(usize),
    SetNoteScroll(usize),
    SetTimeCursor(usize),
    SetTimeScroll(usize),
    SetTimeZoom(usize),
    SetTimeLock(bool),
    Show(Option<Arc<RwLock<MidiClip>>>),
}
impl MidiEditCommand {
    pub fn from_tui_event (state: &MidiEditor, input: &impl EdnInput) -> Usually<Option<Self>> {
        use EdnItem::*;
        let edns = EdnItem::<&str>::read_all(KEYS_EDIT)?;
        for item in edns.iter() {
            if let Exp(e) = item {
                match e.as_slice() {
                    [Sym(key), command, args @ ..] if input.matches_edn(key) => {
                        return Ok(MidiEditCommand::from_edn(state, command, args))
                    }
                    _ => {}
                }
            } else {
                panic!("invalid config")
            }
        }
        Ok(None)
    }
}
handle!(TuiIn: |self: MidiEditor, input|{
    Ok(if let Some(command) = MidiEditCommand::from_tui_event(self, input)? {
        let _undo = command.execute(self)?;
        Some(true)
    } else {
        None
    })
});
//keymap!(KEYS_MIDI_EDITOR = |s: MidiEditor, _input: Event| MidiEditCommand {
    //key(Up)               => SetNoteCursor(s.note_point() + 1),
    //key(Char('w'))        => SetNoteCursor(s.note_point() + 1),
    //key(Down)             => SetNoteCursor(s.note_point().saturating_sub(1)),
    //key(Char('s'))        => SetNoteCursor(s.note_point().saturating_sub(1)),
    //key(Left)             => SetTimeCursor(s.time_point().saturating_sub(s.note_len())),
    //key(Char('a'))        => SetTimeCursor(s.time_point().saturating_sub(s.note_len())),
    //key(Right)            => SetTimeCursor((s.time_point() + s.note_len()) % s.clip_length()),
    //ctrl(alt(key(Up)))    => SetNoteScroll(s.note_point() + 3),
    //ctrl(alt(key(Down)))  => SetNoteScroll(s.note_point().saturating_sub(3)),
    //ctrl(alt(key(Left)))  => SetTimeScroll(s.time_point().saturating_sub(s.time_zoom().get())),
    //ctrl(alt(key(Right))) => SetTimeScroll((s.time_point() + s.time_zoom().get()) % s.clip_length()),
    //ctrl(key(Up))         => SetNoteScroll(s.note_lo().get() + 1),
    //ctrl(key(Down))       => SetNoteScroll(s.note_lo().get().saturating_sub(1)),
    //ctrl(key(Left))       => SetTimeScroll(s.time_start().get().saturating_sub(s.note_len())),
    //ctrl(key(Right))      => SetTimeScroll(s.time_start().get() + s.note_len()),
    //alt(key(Up))          => SetNoteCursor(s.note_point() + 3),
    //alt(key(Down))        => SetNoteCursor(s.note_point().saturating_sub(3)),
    //alt(key(Left))        => SetTimeCursor(s.time_point().saturating_sub(s.time_zoom().get())),
    //alt(key(Right))       => SetTimeCursor((s.time_point() + s.time_zoom().get()) % s.clip_length()),
    //key(Char('d'))        => SetTimeCursor((s.time_point() + s.note_len()) % s.clip_length()),
    //key(Char('z'))        => SetTimeLock(!s.time_lock().get()),
    //key(Char('-'))        => SetTimeZoom(if s.time_lock().get() { s.time_zoom().get() } else { NoteDuration::next(s.time_zoom().get()) }),
    //key(Char('_'))        => SetTimeZoom(if s.time_lock().get() { s.time_zoom().get() } else { NoteDuration::next(s.time_zoom().get()) }),
    //key(Char('='))        => SetTimeZoom(if s.time_lock().get() { s.time_zoom().get() } else { NoteDuration::prev(s.time_zoom().get()) }),
    //key(Char('+'))        => SetTimeZoom(if s.time_lock().get() { s.time_zoom().get() } else { NoteDuration::prev(s.time_zoom().get()) }),
    //key(Enter)            => PutNote,
    //ctrl(key(Enter))      => AppendNote,
    //key(Char(','))        => SetNoteLength(NoteDuration::prev(s.note_len())),
    //key(Char('.'))        => SetNoteLength(NoteDuration::next(s.note_len())),
    //key(Char('<'))        => SetNoteLength(NoteDuration::prev(s.note_len())),
    //key(Char('>'))        => SetNoteLength(NoteDuration::next(s.note_len())),
    ////// TODO: kpat!(Char('/')) => // toggle 3plet
    ////// TODO: kpat!(Char('?')) => // toggle dotted
//});
impl Command<MidiEditor> for MidiEditCommand {
    fn execute (self, state: &mut MidiEditor) -> Perhaps<Self> {
        use MidiEditCommand::*;
        match self {
            Show(clip)        => { state.set_clip(clip.as_ref());   },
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
