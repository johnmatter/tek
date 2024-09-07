use crate::*;

pub fn draw (state: &Arranger<Tui>, to: &mut Tui) -> Perhaps<[u16;4]> {
    let area = to.area();
    let area = [area.x(), area.y(), area.w(), area.h().min((2 + state.tracks.len() * 2) as u16)];
    let tracks = state.tracks.as_slice();
    Layers(&[
        &state.focused.then_some(FillBg(COLOR_BG0)),
        &Split::right()
            .add(TrackNameColumn(tracks, state.selected))
            .add(TrackMonitorColumn(tracks))
            .add(TrackRecordColumn(tracks))
            .add(TrackOverdubColumn(tracks))
            .add(TrackEraseColumn(tracks))
            .add(TrackGainColumn(tracks))
            .add(TrackScenesColumn(tracks, state.scenes.as_slice(), state.selected))
    ]).render(to.with_rect(area))
}

struct TrackNameColumn<'a>(&'a [Sequencer], ArrangerFocus);

impl<'a> Layout<Tui> for TrackNameColumn<'a> {
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        todo!()
    }
}

impl<'a> Render<Tui> for TrackNameColumn<'a> {
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        todo!();
        //let Self(tracks, selected) = self;
        //let yellow = Some(Style::default().yellow().bold().not_dim());
        //let white  = Some(Style::default().white().bold().not_dim());
        //let area = to.area();
        //let area = [area.x(), area.y(), 3 + 5.max(track_name_max_len(tracks)) as u16, area.h()];
        //let offset = 0; // track scroll offset
        //for y in 0..area.h() {
            //if y == 0 {
                //to.blit(&"Mixer", area.x() + 1, area.y() + y, Some(DIM))?;
            //} else if y % 2 == 0 {
                //let index = (y as usize - 2) / 2 + offset;
                //if let Some(track) = tracks.get(index) {
                    //let selected = selected.track() == Some(index);
                    //let style = if selected { yellow } else { white };
                    //to.blit(&format!(" {index:>02} "), area.x(), area.y() + y, style)?;
                    //to.blit(&*track.name.read().unwrap(), area.x() + 4, area.y() + y, style)?;
                //}
            //}
        //}
        //Ok(Some(area))
    }
}

struct TrackMonitorColumn<'a>(&'a [Sequencer]);

impl<'a> Layout<Tui> for TrackMonitorColumn<'a> {
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        todo!()
    }
}

impl<'a> Render<Tui> for TrackMonitorColumn<'a> {
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        todo!();
        //let Self(tracks) = self;
        //let mut area = to.area();
        //let on  = Some(Style::default().not_dim().green().bold());
        //let off = Some(DIM);
        //area.x += 1;
        //for y in 0..area.h() {
            //if y == 0 {
                ////" MON ".blit(to.buffer, area.x, area.y + y, style2)?;
            //} else if y % 2 == 0 {
                //let index = (y as usize - 2) / 2;
                //if let Some(track) = tracks.get(index) {
                    //let style = if track.monitoring { on } else { off };
                    //to.blit(&" MON ", area.x(), area.y() + y, style)?;
                //} else {
                    //area.height = y;
                    //break
                //}
            //}
        //}
        //area.width = 4;
        //Ok(Some(area))
    }
}

struct TrackRecordColumn<'a>(&'a [Sequencer]);

impl<'a> Layout<Tui> for TrackRecordColumn<'a> {
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        todo!()
    }
}

impl<'a> Render<Tui> for TrackRecordColumn<'a> {
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        todo!();
        //let Self(tracks) = self;
        //let mut area = to.area();
        //let on  = Some(Style::default().not_dim().red().bold());
        //let off = Some(Style::default().dim());
        //area.x += 1;
        //for y in 0..area.h() {
            //if y == 0 {
                ////" REC ".blit(to.buffer, area.x, area.y + y, style2)?;
            //} else if y % 2 == 0 {
                //let index = (y as usize - 2) / 2;
                //if let Some(track) = tracks.get(index) {
                    //let style = if track.recording { on } else { off };
                    //to.blit(&" REC ", area.x(), area.y() + y, style)?;
                //} else {
                    //area.height = y;
                    //break
                //}
            //}
        //}
        //area.width = 4;
        //Ok(Some(area))
    }
}

struct TrackOverdubColumn<'a>(&'a [Sequencer]);

impl<'a> Layout<Tui> for TrackOverdubColumn<'a> {
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        todo!()
    }
}

impl<'a> Render<Tui> for TrackOverdubColumn<'a> {
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        todo!();
        //let Self(tracks) = self;
        //let mut area = to.area();
        //let on  = Some(Style::default().not_dim().yellow().bold());
        //let off = Some(Style::default().dim());
        //area.x = area.x + 1;
        //for y in 0..area.h() {
            //if y == 0 {
                ////" OVR ".blit(to.buffer, area.x, area.y + y, style2)?;
            //} else if y % 2 == 0 {
                //let index = (y as usize - 2) / 2;
                //if let Some(track) = tracks.get(index) {
                    //to.blit(&" OVR ", area.x(), area.y() + y, if track.overdub {
                        //on
                    //} else {
                        //off
                    //})?;
                //} else {
                    //area.height = y;
                    //break
                //}
            //}
        //}
        //area.width = 4;
        //Ok(Some(area))
    }
}

struct TrackEraseColumn<'a>(&'a [Sequencer]);

impl<'a> Layout<Tui> for TrackEraseColumn<'a> {
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        todo!()
    }
}

impl<'a> Render<Tui> for TrackEraseColumn<'a> {
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        todo!();
        //let Self(tracks) = self;
        //let mut area = to.area();
        //let off = Some(Style::default().dim());
        //area.x = area.x + 1;
        //for y in 0..area.h() {
            //if y == 0 {
                ////" DEL ".blit(to.buffer, area.x, area.y + y, style2)?;
            //} else if y % 2 == 0 {
                //let index = (y as usize - 2) / 2;
                //if let Some(_) = tracks.get(index) {
                    //to.blit(&" DEL ", area.x(), area.y() + y, off)?;
                //} else {
                    //area.height = y;
                    //break
                //}
            //}
        //}
        //area.width = 4;
        //Ok(Some(area))
    }
}

struct TrackGainColumn<'a>(&'a [Sequencer]);

impl<'a> Layout<Tui> for TrackGainColumn<'a> {
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        todo!()
    }
}

impl<'a> Render<Tui> for TrackGainColumn<'a> {
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        todo!();
        //let Self(tracks) = self;
        //let mut area = to.area();
        //let off = Some(Style::default().dim());
        //area.x = area.x() + 1;
        //for y in 0..area.h() {
            //if y == 0 {
                ////" GAIN ".blit(to.buffer, area.x, area.y + y, style2)?;
            //} else if y % 2 == 0 {
                //let index = (y as usize - 2) / 2;
                //if let Some(_) = tracks.get(index) {
                    //to.blit(&" +0.0 ", area.x(), area.y() + y, off)?;
                //} else {
                    //area.height = y;
                    //break
                //}
            //}
        //}
        //area.width = 7;
        //Ok(Some(area))
    }
}

struct TrackScenesColumn<'a>(&'a [Sequencer], &'a [Scene], ArrangerFocus);

impl<'a> Layout<Tui> for TrackScenesColumn<'a> {
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        todo!()
    }
}

impl<'a> Render<Tui> for TrackScenesColumn<'a> {
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        let Self(tracks, scenes, selected) = self;
        let area = to.area();
        let mut x2 = 0;
        let [x, y, _, height] = area;
        for (scene_index, scene) in scenes.iter().enumerate() {
            let active_scene = selected.scene() == Some(scene_index);
            let sep = Some(if active_scene {
                Style::default().yellow().not_dim()
            } else {
                Style::default().dim()
            });
            for y in y+1..y+height {
                to.blit(&"│", x + x2, y, sep)?;
            }
            let name = scene.name.read().unwrap();
            let mut x3 = name.len() as u16;
            to.blit(&*name, x + x2, y, sep)?;
            for (i, clip) in scene.clips.iter().enumerate() {
                let active_track = selected.track() == Some(i);
                if let Some(clip) = clip {
                    let y2 = y + 2 + i as u16 * 2;
                    let label = match tracks[i].phrases.get(*clip) {
                        Some(phrase) => &format!("{}", phrase.read().unwrap().name.read().unwrap()),
                        None => "...."
                    };
                    to.blit(&label, x + x2, y2, Some(if active_track && active_scene {
                        Style::default().not_dim().yellow().bold()
                    } else {
                        Style::default().not_dim()
                    }))?;
                    x3 = x3.max(label.len() as u16)
                }
            }
            x2 = x2 + x3 + 1;
        }
        Ok(Some([x, y, x2, height]))
    }
}
