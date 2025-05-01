use crate::*;

#[derive(Clone, Debug, PartialEq)] pub enum ClipRenameCommand {
    Begin,
    Cancel,
    Confirm,
    Set(Arc<str>),
}

atom_command!(ClipRenameCommand: |state: MidiPool| {
    ("begin"   [] Some(Self::Begin))
    ("cancel"  [] Some(Self::Cancel))
    ("confirm" [] Some(Self::Confirm))
    ("set" [n: Arc<str>] Some(Self::Set(n.expect("no name"))))
});

command!(|self: ClipRenameCommand, state: MidiPool|if let Some(
    PoolMode::Rename(clip, ref mut old_name)
) = state.mode_mut().clone() {
    match self {
        Self::Set(s) => {
            state.clips()[clip].write().unwrap().name = s;
            return Ok(Some(Self::Set(old_name.clone().into())))
        },
        Self::Confirm => {
            let old_name = old_name.clone();
            *state.mode_mut() = None;
            return Ok(Some(Self::Set(old_name)))
        },
        Self::Cancel => {
            state.clips()[clip].write().unwrap().name = old_name.clone().into();
            return Ok(None)
        },
        _ => unreachable!()
    }
} else {
    unreachable!()
});
