use crate::*;

#[derive(Clone, Debug, PartialEq)]
pub enum TransportCommand {
    Focus(FocusCommand),
    Clock(ClockCommand),
    Playhead(PlayheadCommand),
}

impl<T: TransportControl> Command<T> for TransportCommand {
    fn execute (self, state: &mut T) -> Perhaps<Self> {
        use TransportCommand::{Focus, Clock, Playhead};
        use FocusCommand::{Next, Prev};
        use ClockCommand::{SetBpm, SetQuant, SetSync};
        Ok(Some(match self {
            Focus(Next) => { todo!() }
            Focus(Prev) => { todo!() },
            Focus(_)    => { unimplemented!() },
            Clock(SetBpm(bpm))     => Clock(SetBpm(state.bpm().set(bpm))),
            Clock(SetQuant(quant)) => Clock(SetQuant(state.quant().set(quant))),
            Clock(SetSync(sync))   => Clock(SetSync(state.sync().set(sync))),
            _ => return Ok(None)
        }))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SequencerCommand {
    Focus(FocusCommand),
    Undo,
    Redo,
    Clear,
    Clock(ClockCommand),
    Playhead(PlayheadCommand),
    Phrases(PhrasesCommand),
    Editor(PhraseCommand),
}

impl<T> Command<T> for SequencerCommand
where
    T: PhrasesControl + PhraseControl + ClockApi + PlayheadApi
        + FocusGrid<Item = SequencerFocus> + FocusEnter<Item = SequencerFocus>
{
    fn execute (self, state: &mut T) -> Perhaps<Self> {
        use SequencerCommand::*;
        Ok(match self {
            Focus(cmd)    => cmd.execute(state)?.map(Focus),
            Phrases(cmd)  => cmd.execute(state)?.map(Phrases),
            Editor(cmd)   => cmd.execute(state)?.map(Editor),
            Clock(cmd)    => cmd.execute(state)?.map(Clock),
            Playhead(cmd) => cmd.execute(state)?.map(Playhead),
            Undo  => { todo!() },
            Redo  => { todo!() },
            Clear => { todo!() },
        })
    }
}

#[derive(Clone, Debug)]
pub enum ArrangerCommand {
    Focus(FocusCommand),
    Undo,
    Redo,
    Clear,
    Clock(ClockCommand),
    Playhead(PlayheadCommand),
    Scene(ArrangerSceneCommand),
    Track(ArrangerTrackCommand),
    Clip(ArrangerClipCommand),
    Select(ArrangerSelection),
    Zoom(usize),
    Phrases(PhrasePoolCommand),
    Editor(PhraseCommand),
    EditPhrase(Option<Arc<RwLock<Phrase>>>),
}

impl<T> Command<T> for ArrangerCommand
where
    T: ArrangerControl + HasPhrases + PhraseControl + ClockApi + PlayheadApi
        + FocusGrid<Item = ArrangerFocus> + FocusEnter<Item = ArrangerFocus>
{
    fn execute (self, state: &mut T) -> Perhaps<Self> {
        use ArrangerCommand::*;
        Ok(match self {
            Focus(cmd)         => cmd.execute(state)?.map(Focus),
            Scene(cmd)         => cmd.execute(state)?.map(Scene),
            Track(cmd)         => cmd.execute(state)?.map(Track),
            Clip(cmd)          => cmd.execute(state)?.map(Clip),
            Phrases(cmd)       => cmd.execute(state)?.map(Phrases),
            Editor(cmd)        => cmd.execute(state)?.map(Editor),
            Clock(cmd)         => cmd.execute(state)?.map(Clock),
            Playhead(cmd)      => cmd.execute(state)?.map(Playhead),
            Zoom(zoom)         => { todo!(); },
            Select(selected)   => {
                state.selected = selected;
                None
            },
            EditPhrase(phrase) => {
                state.editor.phrase = phrase.clone();
                state.focus(ArrangerFocus::PhraseEditor);
                state.focus_enter();
                None
            }
        })
    }
}

impl<T: ArrangerControl> Command<T> for ArrangerSceneCommand {
    fn execute (self, state: &mut T) -> Perhaps<Self> {
        todo!();
        Ok(None)
    }
}

impl<T: ArrangerControl> Command<T> for ArrangerTrackCommand {
    fn execute (self, state: &mut T) -> Perhaps<Self> {
        todo!();
        Ok(None)
    }
}

impl<T: ArrangerControl> Command<T> for ArrangerClipCommand {
    fn execute (self, state: &mut T) -> Perhaps<Self> {
        todo!();
        Ok(None)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum PhrasesCommand {
    Select(usize),
    Phrase(PhrasePoolCommand),
    Rename(PhraseRenameCommand),
    Length(PhraseLengthCommand),
}

impl<T: PhrasesControl> Command<T> for PhrasesCommand {
    fn execute (self, state: &mut T) -> Perhaps<Self> {
        Ok(match self {
            Self::Phrase(command) => command.execute(state)?.map(Self::Phrase),
            Self::Rename(command) => command.execute(state)?.map(Self::Rename),
            Self::Length(command) => command.execute(state)?.map(Self::Length),
            Self::Select(phrase) => {
                *state.phrase_index_mut() = phrase;
                None
            },
        })
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum PhraseLengthCommand {
    Begin,
    Next,
    Prev,
    Inc,
    Dec,
    Set(usize),
    Cancel,
}

impl<T: PhrasesControl> Command<T> for PhraseLengthCommand {
    fn execute (self, state: &mut T) -> Perhaps<Self> {
        use PhraseLengthFocus::*;
        use PhraseLengthCommand::*;
        let mode = state.phrases_mode_mut();
        if let Some(PhrasesMode::Length(
            phrase,
            ref mut length,
            ref mut focus,
        )) = mode {
            match self {
                Self::Cancel => {
                    *state.phrases_mode_mut() = None;
                },
                Self::Prev => {
                    focus.prev()
                },
                Self::Next => {
                    focus.next()
                },
                Self::Inc => match focus {
                    Bar  => { *length += 4 * PPQ },
                    Beat => { *length += PPQ },
                    Tick => { *length += 1 },
                },
                Self::Dec => match focus {
                    Bar  => { *length = length.saturating_sub(4 * PPQ) },
                    Beat => { *length = length.saturating_sub(PPQ) },
                    Tick => { *length = length.saturating_sub(1) },
                },
                Self::Set(length) => {
                    let mut phrase = state.phrases[phrase].write().unwrap();
                    let old_length = phrase.length;
                    phrase.length = length;
                    *mode = None;
                    return Ok(Some(Self::Set(old_length)))
                },
                _ => unreachable!()
            }
            Ok(None)
        } else if self == Begin {
            state.phrase_length_begin();
            Ok(None)
        } else {
            unreachable!()
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PhraseRenameCommand {
    Begin,
    Set(String),
    Confirm,
    Cancel,
}

impl<T> Command<T> for PhraseRenameCommand
where
    T: PhrasesControl
{
    fn execute (self, state: &mut T) -> Perhaps<Self> {
        use PhraseRenameCommand::*;
        if let Some(PhrasesMode::Rename(phrase, ref mut old_name)) = state.phrases_mode_mut() {
            match self {
                Set(s) => {
                    state.phrases()[*phrase].write().unwrap().name = s.into();
                    return Ok(Some(Self::Set(old_name.clone())))
                },
                Confirm => {
                    let old_name = old_name.clone();
                    *state.phrases_mode_mut() = None;
                    return Ok(Some(Self::Set(old_name)))
                },
                Cancel => {
                    state.phrases()[*phrase].write().unwrap().name = old_name.clone();
                },
                _ => unreachable!()
            };
            Ok(None)
        } else if self == Begin {
            state.phrase_rename_begin();
            Ok(None)
        } else {
            unreachable!()
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum PhraseCommand {
    // TODO: 1-9 seek markers that by default start every 8th of the phrase
    ToggleDirection,
    EnterEditMode,
    ExitEditMode,
    NoteAppend,
    NoteSet,
    NoteCursorSet(usize),
    NoteLengthSet(usize),
    NoteScrollSet(usize),
    TimeCursorSet(usize),
    TimeScrollSet(usize),
    TimeZoomSet(usize),
}

impl<T> Command<T> for PhraseCommand
where
    T: PhraseControl + FocusEnter
{
    //fn translate (self, state: &PhraseTui<E>) -> Self {
        //use PhraseCommand::*;
        //match self {
            //GoUp    => match state.entered { true => NoteCursorInc, false => NoteScrollInc, },
            //GoDown  => match state.entered { true => NoteCursorDec, false => NoteScrollDec, },
            //GoLeft  => match state.entered { true => TimeCursorDec, false => TimeScrollDec, },
            //GoRight => match state.entered { true => TimeCursorInc, false => TimeScrollInc, },
            //_ => self
        //}
    //}
    fn execute (self, state: &mut T) -> Perhaps<Self> {
        use PhraseCommand::*;
        Ok(match self {
            ToggleDirection => {
                state.phrase_mode_mut() = !state.mode;
                None
            },
            EnterEditMode => {
                state.focus_enter();
                None
            },
            ExitEditMode  => {
                state.focus_exit();
                None
            },
            TimeZoomOut   => {
                let scale = state.time_axis().read().unwrap().scale;
                state.time_axis().write().unwrap().scale = next_note_length(scale);
                None
            },
            TimeZoomIn    => {
                let scale = state.time_axis().read().unwrap().scale;
                state.time_axis().write().unwrap().scale = prev_note_length(scale);
                None
            },
            TimeCursorDec => {
                let scale = state.time_axis().read().unwrap().scale;
                state.time_axis().write().unwrap().point_dec(scale);
                None
            },
            TimeCursorInc => {
                let scale = state.time_axis().read().unwrap().scale;
                state.time_axis().write().unwrap().point_inc(scale);
                None
            },
            TimeScrollDec => {
                let scale = state.time_axis().read().unwrap().scale;
                state.time_axis().write().unwrap().start_dec(scale);
                None
            },
            TimeScrollInc => {
                let scale = state.time_axis().read().unwrap().scale;
                state.time_axis().write().unwrap().start_inc(scale);
                None
            },
            NoteCursorDec => {
                let mut axis = state.note_axis().write().unwrap();
                axis.point_inc(1);
                if let Some(point) = axis.point {
                    if point > 73 { axis.point = Some(73); }
                }
                None
            },
            NoteCursorInc => {
                let mut axis = state.note_axis().write().unwrap();
                axis.point_dec(1);
                if let Some(point) = axis.point {
                    if point < axis.start { axis.start = (point / 2) * 2; }
                }
                None
            },
            NoteScrollDec => {
                state.note_axis().write().unwrap().start_inc(1);
                None
            },
            NoteScrollInc => {
                state.note_axis().write().unwrap().start_dec(1);
                None
            },
            NoteLengthDec => {
                *state.note_len_mut() = prev_note_length(state.note_len());
                None
            },
            NoteLengthInc => {
                *state.note_len_mut() = next_note_length(state.note_len());
                None
            },
            NotePageUp    => {
                let mut axis = state.note_axis().write().unwrap();
                axis.start_dec(3);
                axis.point_dec(3);
                None
            },
            NotePageDown  => {
                let mut axis = state.note_axis().write().unwrap();
                axis.start_inc(3);
                axis.point_inc(3);
                None
            },
            NoteAppend    => if state.focus_entered() {
                state.put();
                state.time_cursor_advance();
                None
            } else {
                None
            },
            NoteSet       => if state.focus_entered() {
                state.put();
                None
            } else {
                None
            },
            _ => unreachable!()
        })
    }
}
