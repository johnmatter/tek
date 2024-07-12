use crate::core::*;
use crate::model::*;
use crate::view::*;

pub struct ArrangerView<'a> {
    scenes:   &'a[Scene],
    tracks:   &'a[Track],
    cursor:   (usize, usize),
    focused:  bool,
    entered:  bool,
    vertical: bool,
}

impl<'a> ArrangerView<'a> {
    pub fn new (app: &'a App, vertical: bool) -> Self {
        Self {
            vertical,
            focused: app.section == AppFocus::Arranger,
            entered: app.entered,
            scenes:  &app.arranger.scenes,
            tracks:  &app.arranger.tracks,
            cursor:  match app.arranger.selected {
                ArrangerFocus::Mix        => (0, 0),
                ArrangerFocus::Scene(s)   => (0, s + 1),
                ArrangerFocus::Track(t)   => (t + 1, 0),
                ArrangerFocus::Clip(t, s) => (t + 1, s + 1),
            },
        }
    }
}

impl<'a> Render for ArrangerView<'a> {
    fn render (&self, buf: &mut Buffer, mut area: Rect) -> Usually<Rect> {
        area.height = area.height.min(1 + if self.vertical {
            self.scenes.len() as u16 * 2
        } else {
            self.tracks.len() as u16 * 2
        });
        fill_bg(buf, area, Nord::bg_lo(self.focused, self.entered));
        area = if self.vertical {
            self.draw_vertical(buf, area)
        } else {
            self.draw_horizontal(buf, area)
        }?;
        if self.focused && self.entered {
            Corners(Style::default().green().not_dim()).draw(buf, area)?;
        }
        Ok(area)
    }
}

impl<'a> ArrangerView<'a> {

    fn draw_vertical (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {

        return Split::right([

            // Scene column
            &|buf: &mut Buffer, area: Rect|{
                let Rect { x, y, height, .. } = area;
                for (scene_index, scene) in self.scenes.iter().enumerate() {
                    if y + 2 * scene_index as u16 >= height {
                        break
                    }
                    let style = Some(Nord::style_hi(
                        self.focused,
                        (0 == self.cursor.0) && (scene_index + 1 == self.cursor.1)
                    ).bold());
                    let y = 1 + y + 2 * scene_index as u16;
                    let playing = scene.clips.iter().enumerate()
                        .all(|(track_index, phrase_index)|match phrase_index {
                            Some(i) => self.tracks[track_index].sequence == Some(*i),
                            None => true
                        });
                    if playing { "" } else { " " }.blit(buf, x+1, y, style)?;
                    scene.name.blit(buf, x + 2, y, style)?;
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
                    track.name.blit(buf, x, y, Some(Style::default().bold()))?;
                    for (scene_index, scene) in self.scenes.iter().enumerate() {
                        if y + 2 * scene_index as u16 >= height {
                            break
                        }
                        let label = match scene.clips.get(track_index) {
                            Some(Some(clip)) => if let Some(phrase) = track.phrases.get(*clip) {
                                let icon = if track.sequence == Some(*clip) { "" } else { "┊" };
                                format!("{icon} {}", phrase.name)
                            } else {
                                format!("    ???   ")
                            },
                            _ => format!("┊ ········")
                        };
                        let hi = (track_index + 1 == self.cursor.0) && (scene_index + 1 == self.cursor.1);
                        let style = Some(Nord::style_hi(self.focused, hi));
                        let y = 1 + y + 2 * scene_index as u16;
                        "┊".blit(buf, x, y + 1, style)?;
                        label.blit(buf, x, y, style)?;
                    }
                    if track_index + 1 == self.cursor.0 {
                        let bg = Nord::bg_hi(self.focused, self.entered);
                        if self.cursor.1 == 0 {
                            let y = area.y;
                            fill_bg(buf, Rect { x, y, width, height: 1 }, bg)
                        } else {
                            let y = 1 + area.y + 2 * (self.cursor.1 as u16 - 1);
                            fill_bg(buf, Rect { x, y, width, height: 2 }, bg)
                        }
                    };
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
                            if self.cursor.0 > 0 {
                                if index == self.cursor.0 - 1 {
                                    "".blit(buf, area.x, area.y + y, style3)?;
                                }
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
                for (i, scene) in self.scenes.iter().enumerate() {
                    let active_scene = self.cursor.1 > 0 && self.cursor.1 - 1 == i;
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
                        let active_track = self.cursor.0 > 0 && self.cursor.0 - 1 == i;
                        if let Some(clip) = clip {
                            let y2 = y + 1 + i as u16 * 2;
                            let label = format!("{}", if let Some(phrase) = self.tracks[i].phrases.get(*clip) {
                                &phrase.name
                            } else {
                                "...."
                            });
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
