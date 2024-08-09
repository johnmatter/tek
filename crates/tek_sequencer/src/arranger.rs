//! Clip launcher and arrangement editor.

use crate::*;

/// Represents the tracks and scenes of the composition.
pub struct Arranger {
    /// Display mode of arranger
    pub mode: ArrangerViewMode,
    /// Currently selected element.
    pub selected: ArrangerFocus,
    /// Collection of tracks.
    pub tracks: Vec<SequencerTrack>,
    /// Collection of scenes.
    pub scenes: Vec<Scene>,
    pub focused: bool,
    pub entered: bool,
    pub fixed_height: bool,
    pub sequencer: Sequencer,
}

/// Display mode of arranger
pub enum ArrangerViewMode {
    Vertical,
    VerticalCompact,
    Horizontal,
}

impl ArrangerViewMode {
    fn to_next (&mut self) {
        *self = match self {
            Self::Vertical        => Self::VerticalCompact,
            Self::VerticalCompact => Self::Horizontal,
            Self::Horizontal      => Self::Vertical,
        }
    }
}

impl Arranger {
    pub fn new () -> Self {
        Self {
            mode:         ArrangerViewMode::Vertical,
            selected:     ArrangerFocus::Clip(0, 0),
            scenes:       vec![],
            tracks:       vec![],
            entered:      true,
            focused:      true,
            fixed_height: false,
            sequencer:    Sequencer::new(),
        }
    }
    pub fn activate (&mut self) {
        match self.selected {
            ArrangerFocus::Scene(s) => {
                for (track_index, track) in self.tracks.iter_mut().enumerate() {
                    track.sequence = self.scenes[s].clips[track_index];
                    track.reset = true;
                }
            },
            ArrangerFocus::Clip(t, s) => {
                self.tracks[t].sequence = self.scenes[s].clips[t];
                self.tracks[t].reset = true;
            },
            _ => {}
        }
    }
    fn show_phrase (&mut self) -> Usually<()> {
        unimplemented!()
        //let phrase = self.phrase();
        //self.sequencer.show(phrase)
    }
    pub fn phrase (&self) -> Option<&Arc<RwLock<Phrase>>> {
        let track_id = self.selected.track()?;
        self.tracks.get(track_id)?.phrases.get((*self.scene()?.clips.get(track_id)?)?)
    }
    pub fn phrase_next (&mut self) {
        let track_index = self.selected.track();
        let scene_index = self.selected.scene();
        track_index
            .and_then(|index|self.tracks.get_mut(index).map(|track|(index, track)))
            .and_then(|(track_index, track)|{
                let phrases = track.phrases.len();
                scene_index
                    .and_then(|index|self.scenes.get_mut(index))
                    .and_then(|scene|{
                        if let Some(phrase_index) = scene.clips[track_index] {
                            if phrase_index >= phrases - 1 {
                                scene.clips[track_index] = None;
                            } else {
                                scene.clips[track_index] = Some(phrase_index + 1);
                            }
                        } else if phrases > 0 {
                            scene.clips[track_index] = Some(0);
                        }
                        Some(())
                    })
            });
    }
    pub fn phrase_prev (&mut self) {
        let track_index = self.selected.track();
        let scene_index = self.selected.scene();
        track_index
            .and_then(|index|self.tracks.get_mut(index).map(|track|(index, track)))
            .and_then(|(track_index, track)|{
                let phrases = track.phrases.len();
                scene_index
                    .and_then(|index|self.scenes.get_mut(index))
                    .and_then(|scene|{
                        if let Some(phrase_index) = scene.clips[track_index] {
                            scene.clips[track_index] = if phrase_index == 0 {
                                None
                            } else {
                                Some(phrase_index - 1)
                            };
                        } else if phrases > 0 {
                            scene.clips[track_index] = Some(phrases - 1);
                        }
                        Some(())
                    })
            });
    }
    pub fn scene (&self) -> Option<&Scene> {
        self.selected.scene().map(|s|self.scenes.get(s)).flatten()
    }
    pub fn scene_mut (&mut self) -> Option<&mut Scene> {
        self.selected.scene().map(|s|self.scenes.get_mut(s)).flatten()
    }
    pub fn scene_next (&mut self) {
        self.selected.scene_next(self.scenes.len() - 1)
    }
    pub fn scene_prev (&mut self) {
        self.selected.scene_prev()
    }
    pub fn scene_add (&mut self, name: Option<&str>) -> Usually<&mut Scene> {
        let clips = vec![None;self.tracks.len()];
        self.scenes.push(match name {
            Some(name) => Scene::new(name, clips),
            None       => Scene::new(&self.scene_default_name(), clips),
        });
        let index = self.scenes.len() - 1;
        Ok(&mut self.scenes[index])
    }
    pub fn scene_del (&mut self) {
        unimplemented!("Arranger::scene_del");
    }
    pub fn scene_default_name (&self) -> String {
        format!("Scene {}", self.scenes.len() + 1)
    }
}

render!(Arranger |self, buf, area| match self.mode {
    ArrangerViewMode::Horizontal =>
        super::arranger_view_h::draw(self, buf, area),
    ArrangerViewMode::Vertical =>
        super::arranger_view_v::draw_expanded(self, buf, area),
    ArrangerViewMode::VerticalCompact =>
        super::arranger_view_v::draw_compact(self, buf, area),
});

/// Key bindings for arranger section.
pub const KEYMAP_ARRANGER: &'static [KeyBinding<Arranger>] = keymap!(Arranger {
    [Char('`'), NONE, "arranger_mode_switch", "switch the display mode", |app: &mut Arranger| {
        app.mode.to_next();
        Ok(true)
    }],
    [Up,    NONE, "arranger_cursor_up",    "move cursor up",    |app: &mut Arranger| {
        match app.mode {
            ArrangerViewMode::Horizontal => app.track_prev(),
            _ => app.scene_prev(),
        };
        app.show_phrase()?;
        Ok(true)
    }],
    [Down,  NONE, "arranger_cursor_down",  "move cursor down",  |app: &mut Arranger| {
        match app.mode {
            ArrangerViewMode::Horizontal => app.track_next(),
            _ => app.scene_next(),
        };
        app.show_phrase()?;
        Ok(true)
    }],
    [Left,  NONE, "arranger_cursor_left",  "move cursor left",  |app: &mut Arranger| {
        match app.mode {
            ArrangerViewMode::Horizontal => app.scene_prev(),
            _ => app.track_prev(),
        };
        app.show_phrase()?;
        Ok(true)
    }],
    [Right, NONE, "arranger_cursor_right", "move cursor right", |app: &mut Arranger| {
        match app.mode {
            ArrangerViewMode::Horizontal => app.scene_next(),
            _ => app.track_next(),
        };
        app.show_phrase()?;
        Ok(true)
    }],
    [Char('.'), NONE, "arranger_increment", "set next clip at cursor", |app: &mut Arranger| {
        app.phrase_next();
        app.sequencer.phrase = app.phrase().map(Clone::clone);
        Ok(true)
    }],
    [Char(','), NONE, "arranger_decrement", "set previous clip at cursor", |app: &mut Arranger| {
        app.phrase_prev();
        app.sequencer.phrase = app.phrase().map(Clone::clone);
        Ok(true)
    }],
    [Enter, NONE, "arranger_activate", "activate item at cursor", |app: &mut Arranger| {
        app.activate();
        Ok(true)
    }],
});
