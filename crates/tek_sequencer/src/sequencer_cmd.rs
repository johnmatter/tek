use crate::*;

#[derive(Clone, PartialEq)]
pub enum SequencerCommand {
    FocusNext,
    FocusPrev,
    FocusUp,
    FocusDown,
    FocusLeft,
    FocusRight,
    Transport(TransportCommand),
    Phrases(PhrasePoolCommand),
    Editor(PhraseEditorCommand),
}
#[derive(Clone, PartialEq)]
pub enum PhrasePoolCommand {
    Prev,
    Next,
    MoveUp,
    MoveDown,
    Delete,
    Append,
    Insert,
    Duplicate,
    RandomColor,
    Edit,
    Rename(PhraseRenameCommand),
    Length(PhraseLengthCommand),
}
#[derive(Clone, PartialEq)]
pub enum PhraseRenameCommand {
    Begin,
    Backspace,
    Append(char),
    Set(String),
    Confirm,
    Cancel,
}
#[derive(Clone, PartialEq)]
pub enum PhraseLengthCommand {
    Begin,
    Next,
    Prev,
    Inc,
    Dec,
    Set(usize),
    Confirm,
    Cancel,
}
#[derive(Clone, PartialEq)]
pub enum PhraseEditorCommand {
    // TODO: 1-9 seek markers that by default start every 8th of the phrase
    ToggleDirection,
    EnterEditMode,
    ExitEditMode,
    NoteLengthDec,
    NoteLengthInc,
    TimeZoomIn,
    TimeZoomOut,
    NoteAppend,
    NoteSet,
    NotePageUp,
    NotePageDown,
    GoUp,
    GoDown,
    GoLeft,
    GoRight,
}
impl<E: Engine> Command<Sequencer<E>> for SequencerCommand {
    fn run (&self, state: &mut Sequencer<E>) -> Perhaps<Self> {
        use SequencerCommand::*;
        match self {
            FocusNext  => { state.focus_next(); },
            FocusPrev  => { state.focus_prev(); },
            FocusUp    => { state.focus_up(); },
            FocusDown  => { state.focus_down(); },
            FocusLeft  => { state.focus_left(); },
            FocusRight => { state.focus_right(); },
            Transport(command) => if let Some(ref transport) = state.transport {
                return command.run(&mut*transport.write().unwrap()).map(|x|x.map(Transport))
            },
            Phrases(command)   => {
                return command.run(&mut*state.phrases.write().unwrap()).map(|x|x.map(Phrases))
            },
            Editor(command)    => {
                return command.run(&mut state.editor).map(|x|x.map(Editor))
            },
        }
        Ok(None)
    }
}
impl<E: Engine> Command<PhrasePool<E>> for PhrasePoolCommand {
    fn run (&self, state: &mut PhrasePool<E>) -> Perhaps<Self> {
        match self {
            Self::Prev => {
                state.select_prev()
            },
            Self::Next => {
                state.select_next()
            },
            Self::Delete => {
                state.delete_selected()
            },
            Self::Append => {
                state.append_new(None, None)
            },
            Self::Insert => {
                state.insert_new(None, None)
            },
            Self::Duplicate => {
                state.insert_dup()
            },
            Self::Edit => {
                todo!();
            }
            Self::RandomColor => {
                state.randomize_color()
            },
            Self::MoveUp => {
                state.move_up()
            },
            Self::MoveDown => {
                state.move_down()
            },
            Self::Rename(PhraseRenameCommand::Begin) => {
                state.begin_rename()
            },
            Self::Rename(_) => {
                unreachable!()
            },
            Self::Length(PhraseLengthCommand::Begin) => {
                state.begin_length()
            },
            Self::Length(_) => {
                unreachable!()
            },
        }
        Ok(None)
    }
}
impl<E: Engine> Command<PhrasePool<E>> for PhraseRenameCommand {
    fn run (&self, state: &mut PhrasePool<E>) -> Perhaps<Self> {
        if let Some(PhrasePoolMode::Rename(phrase, ref mut old_name)) = state.mode {
            match self {
                Self::Begin => {
                    unreachable!();
                },
                Self::Backspace => {
                    let mut phrase = state.phrases[phrase].write().unwrap();
                    let old_name = phrase.name.clone();
                    phrase.name.pop();
                    return Ok(Some(Self::Set(old_name)))
                },
                Self::Append(c) => {
                    let mut phrase = state.phrases[phrase].write().unwrap();
                    let old_name = phrase.name.clone();
                    phrase.name.push(*c);
                    return Ok(Some(Self::Set(old_name)))
                },
                Self::Set(s) => {
                    let mut phrase = state.phrases[phrase].write().unwrap();
                    phrase.name = s.into();
                    return Ok(Some(Self::Set(old_name.clone())))
                },
                Self::Confirm => {
                    let old_name = old_name.clone();
                    state.mode = None;
                    return Ok(Some(Self::Set(old_name)))
                },
                Self::Cancel => {
                    let mut phrase = state.phrases[phrase].write().unwrap();
                    phrase.name = old_name.clone();
                }
            };
            Ok(None)
        } else if *self == Self::Begin {
            todo!()
        } else {
            unreachable!()
        }
    }
}
impl<E: Engine> Command<PhrasePool<E>> for PhraseLengthCommand {
    fn run (&self, state: &mut PhrasePool<E>) -> Perhaps<Self> {
        if let Some(PhrasePoolMode::Length(phrase, ref mut length, ref mut focus)) = state.mode {
            match self {
                Self::Begin => {
                    unreachable!();
                },
                Self::Prev => {
                    focus.prev()
                },
                Self::Next => {
                    focus.next()
                },
                Self::Inc => match focus {
                    PhraseLengthFocus::Bar  => {
                        *length += 4 * PPQ
                    },
                    PhraseLengthFocus::Beat => {
                        *length += PPQ
                    },
                    PhraseLengthFocus::Tick => {
                        *length += 1
                    },
                },
                Self::Dec => match focus {
                    PhraseLengthFocus::Bar  => {
                        *length = length.saturating_sub(4 * PPQ)
                    },
                    PhraseLengthFocus::Beat => {
                        *length = length.saturating_sub(PPQ)
                    },
                    PhraseLengthFocus::Tick => {
                        *length = length.saturating_sub(1)
                    },
                },
                Self::Cancel => {
                    state.mode = None;
                },
                Self::Confirm => {
                    return Self::Set(*length).run(state)
                },
                Self::Set(length) => {
                    let mut phrase = state.phrases[phrase].write().unwrap();
                    let old_length = phrase.length;
                    phrase.length = *length;
                    state.mode = None;
                    return Ok(Some(Self::Set(old_length)))
                },
            }
            Ok(None)
        } else if *self == Self::Begin {
            todo!()
        } else {
            unreachable!()
        }
    }
}
impl<E: Engine> Command<PhraseEditor<E>> for PhraseEditorCommand {
    fn run (&self, state: &mut PhraseEditor<E>) -> Perhaps<Self> {
        match self {
            Self::ToggleDirection => {
                state.mode = !state.mode;
            },
            Self::EnterEditMode => {
                state.entered = true;
            },
            Self::ExitEditMode => {
                state.entered = false;
            },
            Self::TimeZoomOut => {
                state.time_zoom_out()
            },
            Self::TimeZoomIn => {
                state.time_zoom_in()
            },
            Self::NoteLengthDec => {
                state.note_length_dec()
            },
            Self::NoteLengthInc => {
                state.note_length_inc()
            },
            Self::NotePageUp => {
                state.note_page_up()
            },
            Self::NotePageDown => {
                state.note_page_down()
            },
            Self::NoteAppend => if state.entered {
                state.put();
                state.time_cursor_advance();
            },
            Self::NoteSet => if state.entered {
                state.put();
            },
            Self::GoUp => match state.entered {
                true  => state.note_cursor_inc(),
                false => state.note_scroll_inc(),
            },
            Self::GoDown => match state.entered {
                true  => state.note_cursor_dec(),
                false => state.note_scroll_dec(),
            },
            Self::GoLeft => match state.entered {
                true  => state.time_cursor_dec(),
                false => state.time_scroll_dec(),
            },
            Self::GoRight => match state.entered {
                true  => state.time_cursor_inc(),
                false => state.time_scroll_inc(),
            },
        }
        Ok(None)
    }
}
