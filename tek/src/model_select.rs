use crate::*;
pub trait HasSelection {
    fn selected (&self) -> &Selection;
    fn selected_mut (&mut self) -> &mut Selection;
}
/// Represents the current user selection in the arranger
#[derive(PartialEq, Clone, Copy, Debug, Default)] pub enum Selection {
    /// The whole mix is selected
    #[default] Mix,
    /// A track is selected.
    Track(usize),
    /// A scene is selected.
    Scene(usize),
    /// A clip (track × scene) is selected.
    Clip(usize, usize),
}
/// Focus identification methods
impl Selection {
    fn is_mix   (&self) -> bool { matches!(self, Self::Mix) }
    fn is_track (&self) -> bool { matches!(self, Self::Track(_)) }
    fn is_scene (&self) -> bool { matches!(self, Self::Scene(_)) }
    fn is_clip  (&self) -> bool { matches!(self, Self::Clip(_, _)) }
    pub fn track (&self) -> Option<usize> {
        use Selection::*;
        match self { Clip(t, _) => Some(*t), Track(t) => Some(*t), _ => None }
    }
    pub fn scene (&self) -> Option<usize> {
        use Selection::*;
        match self { Clip(_, s) => Some(*s), Scene(s) => Some(*s), _ => None }
    }
    pub fn describe (&self, tracks: &[Track], scenes: &[Scene]) -> Arc<str> {
        format!("Selected: {}", match self {
            Self::Mix => "Everything".to_string(),
            Self::Track(t) => tracks.get(*t).map(|track|format!("T{t}: {}", &track.name))
                .unwrap_or_else(||"T??".into()),
            Self::Scene(s) => scenes.get(*s).map(|scene|format!("S{s}: {}", &scene.name))
                .unwrap_or_else(||"S??".into()),
            Self::Clip(t, s) => match (tracks.get(*t), scenes.get(*s)) {
                (Some(_), Some(scene)) => match scene.clip(*t) {
                    Some(clip) => format!("T{t} S{s} C{}", &clip.read().unwrap().name),
                    None       => format!("T{t} S{s}: Empty")
                },
                _ => format!("T{t} S{s}: Empty"),
            }
        }).into()
    }
}
impl HasSelection for Tek {
    fn selected (&self) -> &Selection { &self.selected }
    fn selected_mut (&mut self) -> &mut Selection { &mut self.selected }
}
