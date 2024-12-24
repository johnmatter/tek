use crate::*;

pub fn to_arranger_clip_command (input: &TuiInput, t: usize, len_t: usize, s: usize, len_s: usize) -> Option<ArrangerCommand> {
    use KeyCode::{Char, Delete};
    use ArrangerCommand     as Cmd;
    use ArrangerSelection   as Select;
    use ArrangerClipCommand as Clip;
    Some(match input.event() {
        key_pat!(Char('w')) => Cmd::Select(if s > 0 { Select::Clip(t, s - 1) } else { Select::Track(t) }),
        key_pat!(Char('s')) => Cmd::Select(Select::Clip(t, (s + 1).min(len_s.saturating_sub(1)))),
        key_pat!(Char('a')) => Cmd::Select(if t > 0 { Select::Clip(t - 1, s) } else { Select::Scene(s) }),
        key_pat!(Char('d')) => Cmd::Select(Select::Clip((t + 1).min(len_t.saturating_sub(1)), s)),
        key_pat!(Char(',')) => Cmd::Clip(Clip::Set(t, s, None)),
        key_pat!(Char('.')) => Cmd::Clip(Clip::Set(t, s, None)),
        key_pat!(Char('<')) => Cmd::Clip(Clip::Set(t, s, None)),
        key_pat!(Char('>')) => Cmd::Clip(Clip::Set(t, s, None)),
        key_pat!(Delete)    => Cmd::Clip(Clip::Set(t, s, None)),
        //key_pat!(Char('c')) => Cmd::Clip(Clip::Color(t, s, ItemPalette::random())),
        //key_pat!(Char('g')) => Cmd::Clip(Clip(Clip::Get(t, s))),
        //key_pat!(Char('s')) => Cmd::Clip(Clip(Clip::Set(t, s))),
        _ => return None
    })
}

command!(|self:ArrangerClipCommand, _state:ArrangerTui|match self {
    _ => None
});

#[derive(Clone, Debug)]
pub enum ArrangerClipCommand {
    Play,
    Get(usize, usize),
    Set(usize, usize, Option<Arc<RwLock<Phrase>>>),
    Edit(Option<Arc<RwLock<Phrase>>>),
    SetLoop(bool),
    RandomColor,
}
