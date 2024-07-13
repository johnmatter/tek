//! Clip launcher and arrangement editor.

use crate::{core::*, model::*, view::*};

/// Key bindings for arranger section.
pub const KEYMAP_ARRANGER: &'static [KeyBinding<App>] = keymap!(App {
    [Char('`'), NONE, "arranger_mode_switch", "switch the display mode", |app: &mut App| {
        app.arranger.mode = !app.arranger.mode;
        Ok(true)
    }],
    [Up,    NONE, "arranger_cursor_up",    "move cursor up",    |app: &mut App| {
        match app.arranger.mode {
            false => app.arranger.scene_prev(),
            true  => app.arranger.track_prev(),
        };
        app.sequencer.show(app.arranger.phrase())?;
        Ok(true)
    }],
    [Down,  NONE, "arranger_cursor_down",  "move cursor down",  |app: &mut App| {
        match app.arranger.mode {
            false => app.arranger.scene_next(),
            true  => app.arranger.track_next(),
        };
        app.sequencer.show(app.arranger.phrase())?;
        Ok(true)
    }],
    [Left,  NONE, "arranger_cursor_left",  "move cursor left",  |app: &mut App| {
        match app.arranger.mode {
            false => app.arranger.track_prev(),
            true  => app.arranger.scene_prev(),
        };
        app.sequencer.show(app.arranger.phrase())?;
        Ok(true)
    }],
    [Right, NONE, "arranger_cursor_right", "move cursor right", |app: &mut App| {
        match app.arranger.mode {
            false => app.arranger.track_next(),
            true  => app.arranger.scene_next()
        };
        app.sequencer.show(app.arranger.phrase())?;
        Ok(true)
    }],
    [Char('.'), NONE, "arranger_increment", "set next clip at cursor", |app: &mut App| {
        app.arranger.phrase_next();
        app.sequencer.phrase = app.arranger.phrase().map(Clone::clone);
        Ok(true)
    }],
    [Char(','), NONE, "arranger_decrement", "set previous clip at cursor", |app: &mut App| {
        app.arranger.phrase_prev();
        app.sequencer.phrase = app.arranger.phrase().map(Clone::clone);
        Ok(true)
    }],
    [Enter, NONE, "arranger_activate", "activate item at cursor", |app: &mut App| {
        app.arranger.activate();
        Ok(true)
    }],
});

/// Represents the tracks and scenes of the composition.
pub struct Arranger {
    /// Display mode of arranger
    pub mode:     bool,
    /// Currently selected element.
    pub selected: ArrangerFocus,
    /// Collection of tracks.
    pub tracks:   Vec<Track>,
    /// Collection of scenes.
    pub scenes:   Vec<Scene>,

    pub focused: bool,
    pub entered: bool,
}

render!(Arranger |self, buf, area| {
    let mut area = area;
    area.height = area.height.min(1 + if self.mode {
        self.tracks.len() as u16 * 2
    } else {
        self.scenes.len() as u16 * 2
    });
    fill_bg(buf, area, Nord::bg_lo(self.focused, self.entered));
    area = if self.mode {
        self.draw_horizontal(buf, area)?
    } else {
        let area = self.draw_vertical(buf, area)?;
        if self.focused && self.entered && self.selected == ArrangerFocus::Mix {
            Corners(Style::default().green().not_dim()).draw(buf, area)?;
        };
        area
    };
    Ok(area)
});

impl Arranger {

    pub fn new () -> Self {
        Self {
            mode:     false,
            selected: ArrangerFocus::Clip(0, 0),
            scenes:   vec![],
            tracks:   vec![],
            entered:  true,
            focused:  true,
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

    fn draw_vertical (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let bg_hi = Nord::bg_hier(self.focused, self.entered);
        let bg_lo = Nord::bg_hi(self.focused, self.entered);

        return Split::right([

            // Scene column
            &|buf: &mut Buffer, area: Rect|{
                let Rect { x, y, width, height } = area;
                for (scene_index, scene) in self.scenes.iter().enumerate() {
                    if y + 2 * scene_index as u16 >= height {
                        break
                    }
                    let active = self.selected == ArrangerFocus::Scene(scene_index);
                    let style = Some(Nord::style_hi(self.focused, active).bold());
                    let y = 1 + y + 2 * scene_index as u16;
                    let playing = scene.clips.iter().enumerate()
                        .all(|(track_index, phrase_index)|match phrase_index {
                            Some(i) => self.tracks[track_index].sequence == Some(*i),
                            None => true
                        });
                    if playing { "" } else { " " }.blit(buf, x+1, y, style)?;
                    scene.name.blit(buf, x + 2, y, style)?;
                    if self.selected.scene() == Some(scene_index) {
                        let selected = self.selected == ArrangerFocus::Scene(scene_index);
                        let area = Rect { x, y, width, height: 2 };
                        if selected {
                            fill_bg(buf, area, bg_hi);
                            if self.focused && self.entered {
                                Corners(Style::default().green().not_dim()).draw(buf, area)?;
                            }
                        } else {
                            fill_bg(buf, area, bg_lo);
                        }
                    }
                }
                let width = 2 + self.scenes.iter()
                    .map(|x|&x.name).fold(0, |x,y|x.max(y.len() as u16+1));
                Ok(Rect { width, ..area })
            },

            // Track columns
            &|buf: &mut Buffer, area: Rect|{
                let Rect { mut x, y, width, height } = area;
                for (track_index, track) in self.tracks.iter().enumerate() {
                    if x >= width {
                        break
                    }
                    let width = 16u16;
                    track.name.blit(buf, x + 1, y, Some(Style::default().bold()))?;
                    for (scene_index, scene) in self.scenes.iter().enumerate() {
                        if y + 2 * scene_index as u16 >= height {
                            break
                        }
                        let label = match scene.clips.get(track_index) {
                            Some(Some(clip)) => if let Some(phrase) = track.phrases.get(*clip) {
                                let icon = if track.sequence == Some(*clip) { "" } else { "┊" };
                                format!("{icon} {}", phrase.read().unwrap().name)
                            } else {
                                format!("    ???   ")
                            },
                            _ => format!("┊ ········")
                        };
                        let hi = self.selected == ArrangerFocus::Clip(track_index, scene_index);
                        let style = Some(Nord::style_hi(self.focused, hi));
                        let y = 1 + y + 2 * scene_index as u16;
                        "┊".blit(buf, x, y + 1, style)?;
                        label.blit(buf, x, y, style)?;
                        if self.selected == ArrangerFocus::Clip(track_index, scene_index) {
                            fill_bg(buf, Rect { x: area.x, y, width: area.width, height: 2 }, bg_lo);
                            fill_bg(buf, Rect { x, y: area.y, width, height: area.height }, bg_lo);
                            let area = Rect { x, y, width, height: 2 };
                            fill_bg(buf, area, bg_hi);
                            if self.focused && self.entered {
                                Corners(Style::default().green().not_dim()).draw(buf, area)?;
                            };
                        }
                    }
                    if self.selected == ArrangerFocus::Track(track_index) {
                        fill_bg(buf, Rect { x, y: area.y, width, height: 1 }, bg_hi);
                        if self.focused && self.entered {
                            Corners(Style::default().green().not_dim())
                                .draw(buf, Rect { x, y: area.y, width, height })?;
                        };
                    }
                    x = x + width as u16;
                }
                Ok(Rect { x: area.x, y, width: x - area.x, height })
            }
        ]).render(buf, area);
    }

    fn draw_horizontal (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let style3 = Some(Style::default().yellow().bold().not_dim());
        let style4 = Some(Style::default().dim());
        let style5 = Some(Style::default().white().bold().not_dim());
        Split::right([

            // Track name
            &|buf: &mut Buffer, mut area: Rect|{
                area.x = area.x + 1;
                let mut width = 0;
                for y in 0..area.height {
                    if y == 0 {
                        //"MIX".blit(buf, area.x + 1, area.y + y, style1)?;
                    } else if y % 2 == 1 {
                        let index = y as usize / 2;
                        if let Some(track) = self.tracks.get(index) {
                            width = width.max(
                                track.name.blit(buf, area.x + 1, area.y + y, style5)?.width
                            );
                            if self.selected == ArrangerFocus::Track(index) {
                                "".blit(buf, area.x, area.y + y, style3)?;
                            }
                        } else {
                            area.height = y;
                            break
                        }
                    }
                }
                area.width = width + 1;
                Ok(area)
            },

            &|buf: &mut Buffer, mut area: Rect|{
                area.x = area.x + 1;
                for y in 0..area.height {
                    if y == 0 {
                        //" MON ".blit(buf, area.x, area.y + y, style2)?;
                    } else if y % 2 == 1 {
                        let index = y as usize / 2;
                        if let Some(track) = self.tracks.get(index) {
                            " MON ".blit(buf, area.x, area.y + y, if track.monitoring {
                                Some(Style::default().not_dim().green().bold())
                            } else {
                                style4
                            })?;
                        } else {
                            area.height = y;
                            break
                        }
                    }
                }
                area.width = 4;
                Ok(area)
            },

            &|buf: &mut Buffer, mut area: Rect|{
                area.x = area.x + 1;
                for y in 0..area.height {
                    if y == 0 {
                        //" REC ".blit(buf, area.x, area.y + y, style2)?;
                    } else if y % 2 == 1 {
                        let index = y as usize / 2;
                        if let Some(track) = self.tracks.get(index) {
                            " REC ".blit(buf, area.x, area.y + y, if track.recording {
                                Some(Style::default().not_dim().red().bold())
                            } else {
                                style4
                            })?;
                        } else {
                            area.height = y;
                            break
                        }
                    }
                }
                area.width = 4;
                Ok(area)
            },

            &|buf: &mut Buffer, mut area: Rect|{
                area.x = area.x + 1;
                for y in 0..area.height {
                    if y == 0 {
                        //" OVR ".blit(buf, area.x, area.y + y, style2)?;
                    } else if y % 2 == 1 {
                        let index = y as usize / 2;
                        if let Some(track) = self.tracks.get(index) {
                            " OVR ".blit(buf, area.x, area.y + y, if track.overdub {
                                Some(Style::default().not_dim().yellow().bold())
                            } else {
                                style4
                            })?;
                        } else {
                            area.height = y;
                            break
                        }
                    }
                }
                area.width = 4;
                Ok(area)
            },

            &|buf: &mut Buffer, mut area: Rect|{
                area.x = area.x + 1;
                for y in 0..area.height {
                    if y == 0 {
                        //" DEL ".blit(buf, area.x, area.y + y, style2)?;
                    } else if y % 2 == 1 {
                        let index = y as usize / 2;
                        if let Some(_) = self.tracks.get(index) {
                            " DEL ".blit(buf, area.x, area.y + y, style4)?;
                        } else {
                            area.height = y;
                            break
                        }
                    }
                }
                area.width = 4;
                Ok(area)
            },

            &|buf: &mut Buffer, mut area: Rect|{
                area.x = area.x + 1;
                for y in 0..area.height {
                    if y == 0 {
                        //" GAIN ".blit(buf, area.x, area.y + y, style2)?;
                    } else if y % 2 == 1 {
                        let index = y as usize / 2;
                        if let Some(_) = self.tracks.get(index) {
                            " +0.0 ".blit(buf, area.x, area.y + y, style4)?;
                        } else {
                            area.height = y;
                            break
                        }
                    }
                }
                area.width = 7;
                Ok(area)
            },

            // Scene columns
            &|buf: &mut Buffer, area: Rect|{
                let mut x2 = 0;
                let Rect { x, y, height, .. } = area;
                for (_scene_index, scene) in self.scenes.iter().enumerate() {
                    let active_scene = false;//self.selected == ArrangerFocus::Scene(i) || cursor.1 > 0 && self.cursor.1 - 1 == i;
                    let sep = Some(if active_scene {
                        Style::default().yellow().not_dim()
                    } else {
                        Style::default().dim()
                    });
                    "╷".blit(buf, x + x2, y, sep)?;
                    for y in y+1..y+height-1 {
                        "┊".blit(buf, x + x2, y, sep)?;
                    }
                    "╵".blit(buf, x + x2, y+height-1, sep)?;

                    let mut x3 = scene.name.len() as u16;
                    scene.name.blit(buf, x + x2, y, Some(Style::default().bold().not_dim()))?;
                    for (i, clip) in scene.clips.iter().enumerate() {
                        let active_track = false;//self.cursor.0 > 0 && self.cursor.0 - 1 == i;
                        if let Some(clip) = clip {
                            let y2 = y + 1 + i as u16 * 2;
                            let label = match self.tracks[i].phrases.get(*clip) {
                                Some(phrase) => &format!("{}", phrase.read().unwrap().name),
                                None => "...."
                            };
                            label.blit(buf, x + x2, y2, Some(if active_track && active_scene {
                                Style::default().not_dim().yellow().bold()
                            } else {
                                Style::default().not_dim()
                            }))?;
                            x3 = x3.max(label.len() as u16)
                        }
                    }
                    x2 = x2 + x3 + 1;
                }
                Ok(Rect { x, y, height, width: x2 })
            },
        ]).render(buf, area)
    }

}

/// Track management methods
impl Arranger {
    pub fn track (&self) -> Option<&Track> {
        self.selected.track().map(|t|self.tracks.get(t)).flatten()
    }
    pub fn track_mut (&mut self) -> Option<&mut Track> {
        self.selected.track().map(|t|self.tracks.get_mut(t)).flatten()
    }
    pub fn track_next (&mut self) {
        self.selected.track_next(self.tracks.len() - 1)
    }
    pub fn track_prev (&mut self) {
        self.selected.track_prev()
    }
    pub fn track_add (&mut self, name: Option<&str>) -> Usually<&mut Track> {
        self.tracks.push(name.map_or_else(
            || Track::new(&self.track_default_name()),
            |name| Track::new(name),
        )?);
        let index = self.tracks.len() - 1;
        Ok(&mut self.tracks[index])
    }
    pub fn track_del (&mut self) {
        unimplemented!("Arranger::track_del");
    }
    pub fn track_default_name (&self) -> String {
        format!("Track {}", self.tracks.len() + 1)
    }
}

/// Scene management methods
impl Arranger {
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
            None       => Scene::new(&self.track_default_name(), clips),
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

/// Phrase management methods
impl Arranger {
    pub fn phrase (&self) -> Option<&Arc<RwLock<Phrase>>> {
        let track_id = self.selected.track()?;
        self.tracks.get(track_id)?.phrases.get((*self.scene()?.clips.get(track_id)?)?)
    }
    //pub fn phrase_mut (&mut self) -> Option<&mut Phrase> {
        //let track_id = self.selected.track()?;
        //let clip = *self.scene()?.clips.get(track_id)?;
        //self.tracks.get_mut(track_id)?.phrases.get_mut(clip?)
    //}
    pub fn phrase_next (&mut self) {
        unimplemented!();
        //if let Some((track_index, track)) = self.track_mut() {
            //let phrases = track.phrases.len();
            //if let Some((_, scene)) = self.scene_mut() {
                //if let Some(phrase_index) = scene.clips[track_index] {
                    //if phrase_index >= phrases - 1 {
                        //scene.clips[track_index] = None;
                    //} else {
                        //scene.clips[track_index] = Some(phrase_index + 1);
                    //}
                //} else if phrases > 0 {
                    //scene.clips[track_index] = Some(0);
                //}
            //}
        //}
    }
    pub fn phrase_prev (&mut self) {
        unimplemented!();
        //if let Some((track_index, track)) = self.track_mut() {
            //let phrases = track.phrases.len();
            //if let Some((_, scene)) = self.scene_mut() {
                //if let Some(phrase_index) = scene.clips[track_index] {
                    //scene.clips[track_index] = if phrase_index == 0 {
                        //None
                    //} else {
                        //Some(phrase_index - 1)
                    //};
                //} else if phrases > 0 {
                    //scene.clips[track_index] = Some(phrases - 1);
                //}
            //}
        //}
    }
}

#[derive(PartialEq)]
/// Represents the current user selection in the arranger
pub enum ArrangerFocus {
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
impl ArrangerFocus {
    pub fn is_track (&self) -> bool {
        match self { Self::Track(_) => true, _ => false }
    }
    pub fn is_scene (&self) -> bool {
        match self { Self::Scene(_) => true, _ => false }
    }
    pub fn is_clip (&self) -> bool {
        match self { Self::Clip(_, _) => true, _ => false }
    }
}

/// Track focus methods
impl ArrangerFocus {
    pub fn track (&self) -> Option<usize> {
        match self {
            Self::Clip(t, _) => Some(*t),
            Self::Track(t)   => Some(*t),
            _ => None
        }
    }
    pub fn track_next (&mut self, last_track: usize) {
        *self = match self {
            Self::Mix        => Self::Track(0),
            Self::Track(t)   => Self::Track(last_track.min(*t + 1)),
            Self::Scene(s)   => Self::Clip(0, *s),
            Self::Clip(t, s) => Self::Clip(last_track.min(*t + 1), *s),
        }
    }
    pub fn track_prev (&mut self) {
        *self = match self {
            Self::Mix      => Self::Mix,
            Self::Scene(s) => Self::Scene(*s),
            Self::Track(t) => if *t == 0 {
                Self::Mix
            } else {
                Self::Track(*t - 1)
            },
            Self::Clip(t, s) => if *t == 0 {
                Self::Scene(*s)
            } else {
                Self::Clip(t.saturating_sub(1), *s)
            }
        }
    }
}

/// Scene focus methods
impl ArrangerFocus {
    pub fn scene (&self) -> Option<usize> {
        match self {
            Self::Clip(_, s) => Some(*s),
            Self::Scene(s)   => Some(*s),
            _ => None
        }
    }
    pub fn scene_next (&mut self, last_scene: usize) {
        *self = match self {
            Self::Mix        => Self::Scene(0),
            Self::Track(t)   => Self::Clip(*t, 0),
            Self::Scene(s)   => Self::Scene(last_scene.min(*s + 1)),
            Self::Clip(t, s) => Self::Clip(*t, last_scene.min(*s + 1)),
        }
    }
    pub fn scene_prev (&mut self) {
        *self = match self {
            Self::Mix      => Self::Mix,
            Self::Track(t) => Self::Track(*t),
            Self::Scene(s) => if *s == 0 {
                Self::Mix
            } else {
                Self::Scene(*s - 1)
            },
            Self::Clip(t, s) => if *s == 0 {
                Self::Track(*t)
            } else {
                Self::Clip(*t, s.saturating_sub(1))
            }
        }
    }
}
