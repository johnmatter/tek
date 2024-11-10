use crate::*;

pub struct ArrangementEditor<E: Engine> {
    pub state:    Arrangement,
    /// Currently selected element.
    pub selected: ArrangementEditorFocus,
    /// Display mode of arranger
    pub mode:     ArrangementEditorMode,
    /// Background color of arrangement
    pub color:    ItemColor,
    /// Width and height of arrangement area at last render
    pub size:     Measure<E>,
    /// Whether the arranger is currently focused
    pub focused:  bool,
    /// Whether this is currently in edit mode
    pub entered:  bool,
}

/// Display mode of arranger
#[derive(Clone, PartialEq)]
pub enum ArrangementEditorMode {
    /// Tracks are rows
    Horizontal,
    /// Tracks are columns
    Vertical(usize),
}

/// Arranger display mode can be cycled
impl ArrangementEditorMode {
    /// Cycle arranger display mode
    pub fn to_next (&mut self) {
        *self = match self {
            Self::Horizontal  => Self::Vertical(1),
            Self::Vertical(1) => Self::Vertical(2),
            Self::Vertical(2) => Self::Vertical(2),
            Self::Vertical(0) => Self::Horizontal,
            Self::Vertical(_) => Self::Vertical(0),
        }
    }
}

impl<E: Engine> Audio for ArrangementEditor<E> {
    #[inline] fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        self.state.process(client, scope)
    }
}

impl Content for ArrangementEditor<Tui> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        Layers::new(move |add|{
            match self.mode {
                ArrangementEditorMode::Horizontal =>
                    add(&HorizontalArranger(&self))?,
                ArrangementEditorMode::Vertical(factor) =>
                    add(&VerticalArranger(&self, factor))?
            };
            add(&self.size)
        })
    }
}

impl<E: Engine> ArrangementEditor<E> {
    pub fn new (state: Arrangement) -> Self {
        Self {
            state,
            selected: ArrangementEditorFocus::Clip(0, 0),
            mode:     ArrangementEditorMode::Vertical(2),
            color:    Color::Rgb(28, 35, 25).into(),
            size:     Measure::new(),
            focused:  false,
            entered:  false,
        }
    }
}

impl<E: Engine> ArrangementEditor<E> {
    pub fn track (&self) -> Option<&ArrangementTrack> {
        self.selected.track().map(|t|self.state.tracks.get(t)).flatten()
    }
    pub fn track_mut (&mut self) -> Option<&mut ArrangementTrack> {
        self.selected.track().map(|t|self.state.tracks.get_mut(t)).flatten()
    }
    pub fn scene (&self) -> Option<&ArrangementScene> {
        self.selected.scene().map(|s|self.state.scenes.get(s)).flatten()
    }
    pub fn scene_mut (&mut self) -> Option<&mut ArrangementScene> {
        self.selected.scene().map(|s|self.state.scenes.get_mut(s)).flatten()
    }
    pub fn phrase (&self) -> Option<Arc<RwLock<Phrase>>> {
        self.scene()?.clips.get(self.selected.track()?)?.clone()
    }
    pub fn track_del (&mut self) {
        if let Some(index) = self.selected.track() { self.state.track_del(index); }
    }
    pub fn scene_del (&mut self) {
        if let Some(index) = self.selected.scene() { self.state.scene_del(index); }
    }
    pub fn track_widths (&self) -> Vec<(usize, usize)> {
        let mut widths = vec![];
        let mut total = 0;
        for track in self.tracks.iter() {
            let width = track.width;
            widths.push((width, total));
            total += width;
        }
        widths.push((0, total));
        widths
    }
    pub fn phrase_del (&mut self) {
        let track_index = self.selected.track();
        let scene_index = self.selected.scene();
        track_index
            .and_then(|index|self.tracks.get_mut(index).map(|track|(index, track)))
            .map(|(track_index, _)|scene_index
                .and_then(|index|self.scenes.get_mut(index))
                .map(|scene|scene.clips[track_index] = None));
    }
    pub fn phrase_put (&mut self) {
        if let ArrangementEditorFocus::Clip(track, scene) = self.selected {
            self.scenes[scene].clips[track] = Some(self.phrases.read().unwrap().phrase().clone());
        }
    }
    pub fn phrase_get (&mut self) {
        if let ArrangementEditorFocus::Clip(track, scene) = self.selected {
            if let Some(phrase) = &self.scenes[scene].clips[track] {
                let mut phrases = self.phrases.write().unwrap();
                if let Some(index) = phrases.index_of(&*phrase.read().unwrap()) {
                    phrases.phrase = index;
                }
            }
        }
    }
    pub fn phrase_next (&mut self) {
        if let ArrangementEditorFocus::Clip(track, scene) = self.selected {
            if let Some(ref mut phrase) = self.scenes[scene].clips[track] {
                let phrases = self.phrases.read().unwrap();
                let index = phrases.index_of(&*phrase.read().unwrap());
                if let Some(index) = index {
                    if index < phrases.phrases.len().saturating_sub(1) {
                        *phrase = phrases.phrases[index + 1].clone();
                    }
                }
            }
        }
    }
    pub fn phrase_prev (&mut self) {
        if let ArrangementEditorFocus::Clip(track, scene) = self.selected {
            if let Some(ref mut phrase) = self.scenes[scene].clips[track] {
                let phrases = self.phrases.read().unwrap();
                let index = phrases.index_of(&*phrase.read().unwrap());
                if let Some(index) = index {
                    if index > 0 {
                        *phrase = phrases.phrases[index - 1].clone();
                    }
                }
            }
        }
    }
}
