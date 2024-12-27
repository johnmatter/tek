use crate::*;
#[derive(PartialEq, Clone, Copy, Debug)]
/// Represents the current user selection in the arranger
pub enum ArrangerSelection {
    /// The whole mix is selected
    Mix,
    /// A track is selected.
    Track(usize),
    /// A scene is selected.
    Scene(usize),
    /// A clip (track × scene) is selected.
    Clip(usize, usize),
}
/// Focus identification methods
impl ArrangerSelection {
    pub fn is_mix   (&self) -> bool { matches!(self, Self::Mix) }
    pub fn is_track (&self) -> bool { matches!(self, Self::Track(_)) }
    pub fn is_scene (&self) -> bool { matches!(self, Self::Scene(_)) }
    pub fn is_clip  (&self) -> bool { matches!(self, Self::Clip(_, _)) }
    pub fn description (
        &self,
        tracks: &[ArrangerTrack],
        scenes: &[ArrangerScene],
    ) -> String {
        format!("Selected: {}", match self {
            Self::Mix => "Everything".to_string(),
            Self::Track(t)  => match tracks.get(*t) {
                Some(track) => format!("T{t}: {}", &track.name.read().unwrap()),
                None        => "T??".into(),
            },
            Self::Scene(s)  => match scenes.get(*s) {
                Some(scene) => format!("S{s}: {}", &scene.name.read().unwrap()),
                None        => "S??".into(),
            },
            Self::Clip(t, s) => match (tracks.get(*t), scenes.get(*s)) {
                (Some(_), Some(scene)) => match scene.clip(*t) {
                    Some(clip) => format!("T{t} S{s} C{}", &clip.read().unwrap().name),
                    None       => format!("T{t} S{s}: Empty")
                },
                _ => format!("T{t} S{s}: Empty"),
            }
        })
    }
    pub fn track (&self) -> Option<usize> {
        use ArrangerSelection::*;
        match self {
            Clip(t, _) => Some(*t),
            Track(t)   => Some(*t),
            _ => None
        }
    }
    pub fn scene (&self) -> Option<usize> {
        use ArrangerSelection::*;
        match self {
            Clip(_, s) => Some(*s),
            Scene(s)   => Some(*s),
            _ => None
        }
    }
}
