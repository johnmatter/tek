use crate::*;

/// Sections in the arranger app that may be focused
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ArrangerViewFocus {
    /// The transport (toolbar) is focused
    Transport,
    /// The arrangement (grid) is focused
    Arrangement,
    /// The phrase list (pool) is focused
    PhrasePool,
    /// The phrase editor (sequencer) is focused
    PhraseEditor,
}

/// Focus layout of arranger app
impl<E: Engine> FocusGrid for ArrangerView<E> {
    type Item = ArrangerViewFocus;
    fn cursor (&self) -> (usize, usize) { self.focus_cursor }
    fn cursor_mut (&mut self) -> &mut (usize, usize) { &mut self.focus_cursor }
    fn focus_enter (&mut self) {
        let focused = self.focused();
        if !self.entered {
            self.entered = true;
            use ArrangerViewFocus::*;
            if let Some(transport) = self.transport.as_ref() {
                //transport.write().unwrap().entered = focused == Transport
            }
            self.arrangement.entered = focused == Arrangement;
            self.phrases.write().unwrap().entered = focused == PhrasePool;
            self.editor.entered = focused == PhraseEditor;
        }
    }
    fn focus_exit (&mut self) {
        if self.entered {
            self.entered = false;
            self.arrangement.entered = false;
            self.editor.entered = false;
            self.phrases.write().unwrap().entered = false;
        }
    }
    fn entered (&self) -> Option<ArrangerViewFocus> {
        if self.entered {
            Some(self.focused())
        } else {
            None
        }
    }
    fn layout (&self) -> &[&[ArrangerViewFocus]] {
        use ArrangerViewFocus::*;
        &[
            &[Transport,   Transport],
            &[Arrangement, Arrangement],
            &[PhrasePool,  PhraseEditor],
        ]
    }
    fn update_focus (&mut self) {
        use ArrangerViewFocus::*;
        let focused = self.focused();
        if let Some(transport) = self.transport.as_ref() {
            transport.write().unwrap().focused = focused == Transport
        }
        self.arrangement.focused = focused == Arrangement;
        self.phrases.write().unwrap().focused = focused == PhrasePool;
        self.editor.focused = focused == PhraseEditor;
        self.update_status();
    }
}

#[derive(PartialEq, Clone, Copy)]
/// Represents the current user selection in the arranger
pub enum ArrangementEditorFocus {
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
impl ArrangementEditorFocus {
    pub fn description <E: Engine> (
        &self,
        tracks: &Vec<ArrangementTrack>,
        scenes: &Vec<ArrangementScene>,
    ) -> String {
        format!("Selected: {}", match self {
            Self::Mix => format!("Everything"),
            Self::Track(t)  => match tracks.get(*t) {
                Some(track) => format!("T{t}: {}", &track.name.read().unwrap()),
                None        => format!("T??"),
            },
            Self::Scene(s)  => match scenes.get(*s) {
                Some(scene) => format!("S{s}: {}", &scene.name.read().unwrap()),
                None        => format!("S??"),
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
    pub fn is_mix   (&self) -> bool { match self { Self::Mix        => true, _ => false } }
    pub fn is_track (&self) -> bool { match self { Self::Track(_)   => true, _ => false } }
    pub fn is_scene (&self) -> bool { match self { Self::Scene(_)   => true, _ => false } }
    pub fn is_clip  (&self) -> bool { match self { Self::Clip(_, _) => true, _ => false } }
    pub fn track (&self) -> Option<usize> {
        match self { Self::Clip(t, _) => Some(*t), Self::Track(t) => Some(*t), _ => None }
    }
    pub fn track_next (&mut self, last_track: usize) {
        *self = match self {
            Self::Mix =>
                Self::Track(0),
            Self::Track(t) =>
                Self::Track(last_track.min(*t + 1)),
            Self::Scene(s) =>
                Self::Clip(0, *s),
            Self::Clip(t, s) =>
                Self::Clip(last_track.min(*t + 1), *s),
        }
    }
    pub fn track_prev (&mut self) {
        *self = match self {
            Self::Mix =>
                Self::Mix,
            Self::Scene(s) =>
                Self::Scene(*s),
            Self::Track(t) =>
                if *t == 0 { Self::Mix } else { Self::Track(*t - 1) },
            Self::Clip(t, s) =>
                if *t == 0 { Self::Scene(*s) } else { Self::Clip(t.saturating_sub(1), *s) }
        }
    }
    pub fn scene (&self) -> Option<usize> {
        match self { Self::Clip(_, s) => Some(*s), Self::Scene(s) => Some(*s), _ => None }
    }
    pub fn scene_next (&mut self, last_scene: usize) {
        *self = match self {
            Self::Mix =>
                Self::Scene(0),
            Self::Track(t) =>
                Self::Clip(*t, 0),
            Self::Scene(s) =>
                Self::Scene(last_scene.min(*s + 1)),
            Self::Clip(t, s) =>
                Self::Clip(*t, last_scene.min(*s + 1)),
        }
    }
    pub fn scene_prev (&mut self) {
        *self = match self {
            Self::Mix =>
                Self::Mix,
            Self::Track(t) =>
                Self::Track(*t),
            Self::Scene(s) =>
                if *s == 0 { Self::Mix } else { Self::Scene(*s - 1) },
            Self::Clip(t, s) =>
                if *s == 0 { Self::Track(*t) } else { Self::Clip(*t, s.saturating_sub(1)) }
        }
    }
}
