use crate::*;

pub fn draw (state: &Arranger, buf: &mut Buffer, mut area: Rect) -> Usually<Rect> {
    area.height = area.height.min((2 + state.tracks.len() * 2) as u16);
    let tracks = state.tracks.as_slice();
    Layered::new()
        //.add(FillBg(Nord::bg_lo(state.focused, state.entered)))
        .add(Split::right()
            .add(TrackNameColumn(tracks, state.selected))
            .add(TrackMonitorColumn(tracks))
            .add(TrackRecordColumn(tracks))
            .add(TrackOverdubColumn(tracks))
            .add(TrackEraseColumn(tracks))
            .add(TrackGainColumn(tracks))
            .add(TrackScenesColumn(tracks, state.scenes.as_slice(), state.selected)))
        .render(buf, area)
}

struct TrackNameColumn<'a>(&'a [Sequencer], ArrangerFocus);

impl<'a> Render for TrackNameColumn<'a> {
    fn render (&self, buf: &mut Buffer, mut area: Rect) -> Usually<Rect> {
        let Self(tracks, selected) = self;
        let yellow = Some(Style::default().yellow().bold().not_dim());
        let white  = Some(Style::default().white().bold().not_dim());
        area.width = 3 + 5.max(track_name_max_len(tracks)) as u16;
        let offset = 0; // track scroll offset
        for y in 0..area.height {
            if y == 0 {
                "Mixer".blit(buf, area.x + 1, area.y + y, Some(DIM))?;
            } else if y % 2 == 0 {
                let index = (y as usize - 2) / 2 + offset;
                if let Some(track) = tracks.get(index) {
                    let selected = selected.track() == Some(index);
                    let style = if selected { yellow } else { white };
                    format!(" {index:>02} ").blit(buf, area.x, area.y + y, style)?;
                    track.name.read().unwrap().blit(buf, area.x + 4, area.y + y, style)?;
                }
            }
        }
        Ok(area)
    }
}

struct TrackMonitorColumn<'a>(&'a [Sequencer]);

impl<'a> Render for TrackMonitorColumn<'a> {
    fn render (&self, buf: &mut Buffer, mut area: Rect) -> Usually<Rect> {
        let Self(tracks) = self;
        let on  = Some(Style::default().not_dim().green().bold());
        let off = Some(DIM);
        area.x += 1;
        for y in 0..area.height {
            if y == 0 {
                //" MON ".blit(buf, area.x, area.y + y, style2)?;
            } else if y % 2 == 0 {
                let index = (y as usize - 2) / 2;
                if let Some(track) = tracks.get(index) {
                    let style = if track.monitoring { on } else { off };
                    " MON ".blit(buf, area.x, area.y + y, style)?;
                } else {
                    area.height = y;
                    break
                }
            }
        }
        area.width = 4;
        Ok(area)
    }
}

struct TrackRecordColumn<'a>(&'a [Sequencer]);

impl<'a> Render for TrackRecordColumn<'a> {
    fn render (&self, buf: &mut Buffer, mut area: Rect) -> Usually<Rect> {
        let Self(tracks) = self;
        let on  = Some(Style::default().not_dim().red().bold());
        let off = Some(Style::default().dim());
        area.x += 1;
        for y in 0..area.height {
            if y == 0 {
                //" REC ".blit(buf, area.x, area.y + y, style2)?;
            } else if y % 2 == 0 {
                let index = (y as usize - 2) / 2;
                if let Some(track) = tracks.get(index) {
                    let style = if track.recording { on } else { off };
                    " REC ".blit(buf, area.x, area.y + y, style)?;
                } else {
                    area.height = y;
                    break
                }
            }
        }
        area.width = 4;
        Ok(area)
    }
}

struct TrackOverdubColumn<'a>(&'a [Sequencer]);

impl<'a> Render for TrackOverdubColumn<'a> {
    fn render (&self, buf: &mut Buffer, mut area: Rect) -> Usually<Rect> {
        let Self(tracks) = self;
        let on  = Some(Style::default().not_dim().yellow().bold());
        let off = Some(Style::default().dim());
        area.x = area.x + 1;
        for y in 0..area.height {
            if y == 0 {
                //" OVR ".blit(buf, area.x, area.y + y, style2)?;
            } else if y % 2 == 0 {
                let index = (y as usize - 2) / 2;
                if let Some(track) = tracks.get(index) {
                    " OVR ".blit(buf, area.x, area.y + y, if track.overdub {
                        on
                    } else {
                        off
                    })?;
                } else {
                    area.height = y;
                    break
                }
            }
        }
        area.width = 4;
        Ok(area)
    }
}

struct TrackEraseColumn<'a>(&'a [Sequencer]);

impl<'a> Render for TrackEraseColumn<'a> {
    fn render (&self, buf: &mut Buffer, mut area: Rect) -> Usually<Rect> {
        let Self(tracks) = self;
        let off = Some(Style::default().dim());
        area.x = area.x + 1;
        for y in 0..area.height {
            if y == 0 {
                //" DEL ".blit(buf, area.x, area.y + y, style2)?;
            } else if y % 2 == 0 {
                let index = (y as usize - 2) / 2;
                if let Some(_) = tracks.get(index) {
                    " DEL ".blit(buf, area.x, area.y + y, off)?;
                } else {
                    area.height = y;
                    break
                }
            }
        }
        area.width = 4;
        Ok(area)
    }
}

struct TrackGainColumn<'a>(&'a [Sequencer]);

impl<'a> Render for TrackGainColumn<'a> {
    fn render (&self, buf: &mut Buffer, mut area: Rect) -> Usually<Rect> {
        let Self(tracks) = self;
        let off = Some(Style::default().dim());
        area.x = area.x + 1;
        for y in 0..area.height {
            if y == 0 {
                //" GAIN ".blit(buf, area.x, area.y + y, style2)?;
            } else if y % 2 == 0 {
                let index = (y as usize - 2) / 2;
                if let Some(_) = tracks.get(index) {
                    " +0.0 ".blit(buf, area.x, area.y + y, off)?;
                } else {
                    area.height = y;
                    break
                }
            }
        }
        area.width = 7;
        Ok(area)
    }
}

struct TrackScenesColumn<'a>(&'a [Sequencer], &'a [Scene], ArrangerFocus);

impl<'a> Render for TrackScenesColumn<'a> {
    fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let Self(tracks, scenes, selected) = self;
        let mut x2 = 0;
        let Rect { x, y, height, .. } = area;
        for (scene_index, scene) in scenes.iter().enumerate() {
            let active_scene = selected.scene() == Some(scene_index);
            let sep = Some(if active_scene {
                Style::default().yellow().not_dim()
            } else {
                Style::default().dim()
            });
            for y in y+1..y+height {
                "│".blit(buf, x + x2, y, sep)?;
            }
            let name = scene.name.read().unwrap();
            let mut x3 = name.len() as u16;
            name.blit(buf, x + x2, y, sep)?;
            for (i, clip) in scene.clips.iter().enumerate() {
                let active_track = selected.track() == Some(i);
                if let Some(clip) = clip {
                    let y2 = y + 2 + i as u16 * 2;
                    let label = match tracks[i].phrases.get(*clip) {
                        Some(phrase) => &format!("{}", phrase.read().unwrap().name.read().unwrap()),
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
    }
}
