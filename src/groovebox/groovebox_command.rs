use crate::*;
use super::*;

use self::GrooveboxCommand as Cmd;
use ClockCommand::{Play, Pause};

pub enum GrooveboxCommand {
    Compact(bool),
    History(isize),
    Clock(ClockCommand),
    Pool(PoolCommand),
    Editor(MidiEditCommand),
    Enqueue(Option<Arc<RwLock<MidiClip>>>),
    Sampler(SamplerCommand),
}

command!(<'a>|self: GrooveboxCommand, state: Groovebox<'a>|match self {
    Self::Enqueue(phrase) => {
        state.player.enqueue_next(phrase.as_ref());
        None
    },
    Self::Pool(cmd) => match cmd {
        // autoselect: automatically load selected phrase in editor
        PoolCommand::Select(_) => {
            let undo = cmd.delegate(&mut state.pool, Self::Pool)?;
            state.editor.set_phrase(Some(state.pool.phrase()));
            undo
        },
        // update color in all places simultaneously
        PoolCommand::Phrase(SetColor(index, _)) => {
            let undo = cmd.delegate(&mut state.pool, Self::Pool)?;
            state.editor.set_phrase(Some(state.pool.phrase()));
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

handle!(<Tui>|self: Groovebox<'static>, input|
    GrooveboxCommand::execute_with_state(self, input.event()));

keymap!(<'a> KEYS_GROOVEBOX = |state: Groovebox<'static>, input: Event| GrooveboxCommand {
    // Tab: Toggle compact mode
    key(Tab) => Cmd::Compact(!state.compact),
    // q: Enqueue currently edited phrase
    key(Char('q')) => Cmd::Enqueue(Some(state.pool.phrase().clone())),
    // 0: Enqueue phrase 0 (stop all)
    key(Char('0')) => Cmd::Enqueue(Some(state.pool.phrases()[0].clone())),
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
    // e: Toggle between editing currently playing or other phrase
    shift(key(Char('e'))) => if let Some((_, Some(playing))) = state.player.play_phrase() {
        let editing  = state.editor.phrase().as_ref().map(|p|p.read().unwrap().clone());
        let selected = state.pool.phrase().clone();
        Cmd::Editor(Show(Some(if Some(selected.read().unwrap().clone()) != editing {
            selected
        } else {
            playing.clone()
        })))
    } else {
        return None
    },
}, if let Some(command) = MidiEditCommand::input_to_command(&state.editor, input) {
    Cmd::Editor(command)
} else if let Some(command) = PoolCommand::input_to_command(&state.pool, input) {
    Cmd::Pool(command)
} else {
    return None
});
