use crate::*;

/// Draw arranger with 1 row per scene.
pub fn draw_compact_1 <'a> (
    state: &Arranger<TuiOutput<'a>, Rect>, to: &mut TuiOutput<'a>
) -> Perhaps<Rect> {
    let track_cols = track_clip_name_lengths(state.tracks.as_slice());
    let scene_rows = (0..=state.scenes.len()).map(|i|(96, 96*i)).collect::<Vec<_>>();
    draw(state, to, track_cols.as_slice(), scene_rows.as_slice())
}

/// Draw arranger with 2 rows per scene.
pub fn draw_compact_2 <'a> (
    state: &Arranger<TuiOutput<'a>, Rect>, to: &mut TuiOutput<'a>
) -> Perhaps<Rect> {
    let track_cols = track_clip_name_lengths(state.tracks.as_slice());
    let scene_rows = (0..=state.scenes.len()).map(|i|(192, 192*i)).collect::<Vec<_>>();
    draw(state, to, track_cols.as_slice(), scene_rows.as_slice())
}

/// Draw arranger with number of rows per scene proportional to duration of scene.
pub fn draw_expanded <'a> (
    state: &Arranger<TuiOutput<'a>, Rect>, to: &mut TuiOutput<'a>
) -> Perhaps<Rect> {
    let track_cols = track_clip_name_lengths(state.tracks.as_slice());
    let scene_rows = scene_ppqs(state.tracks.as_slice(), state.scenes.as_slice());
    draw(state, to, track_cols.as_slice(), scene_rows.as_slice())
}

pub fn draw <'a, 'b> (
    state: &Arranger<TuiOutput<'a>, Rect>,
    to:    &mut TuiOutput<'a>,
    cols:  &'b [(usize, usize)],
    rows:  &'b [(usize, usize)],
) -> Perhaps<Rect> {
    let mut area = to.area;
    area.height = 2 + (rows[rows.len() - 1].1 / 96) as u16;
    let offset = 3 + scene_name_max_len(state.scenes.as_ref()) as u16;
    let tracks = state.tracks.as_ref();
    let scenes = state.scenes.as_ref();
    Layered::new()
        //.add_ref(&FillBg(Color::Rgb(30, 33, 36)))//COLOR_BG1))//bg_lo(state.focused, state.entered)))
        .add_ref(&ColumnSeparators(offset, cols))
        .add_ref(&RowSeparators(rows))
        .add_ref(&CursorFocus(state.selected, offset, cols, rows))
        .add_ref(&Split::down()
            .add_ref(&TracksHeader(offset, cols, tracks))
            .add_ref(&SceneRows(offset, cols, rows, tracks, scenes)))
        .render(to)
}

struct ColumnSeparators<'a>(u16, &'a [(usize, usize)]);

impl<'a> Render<TuiOutput<'a>, Rect> for ColumnSeparators<'a> {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        let area = to.area;
        let Self(offset, cols) = self;
        let style = Some(Style::default().fg(Nord::SEPARATOR));
        for (_, x) in cols.iter() {
            let x = offset + area.x + *x as u16 - 1;
            for y in area.y..area.height+area.y {
                "▎".blit(to.buffer, x, y, style)?;
            }
        }
        Ok(Some(area))
    }
}

struct RowSeparators<'a>(&'a [(usize, usize)]);

impl<'a> Render<TuiOutput<'a>, Rect> for RowSeparators<'a> {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        let mut area = to.area;
        let Self(rows) = self;
        for (_, y) in rows.iter() {
            let y = area.y + (*y / 96) as u16 + 1;
            if y >= to.buffer.area.height {
                break
            }
            for x in area.x..area.width+area.y-2 {
                let cell = to.buffer.get_mut(x, y);
                cell.modifier = Modifier::UNDERLINED;
                cell.underline_color = Nord::SEPARATOR;
            }
        }
        Ok(Some(area))
    }
}

struct CursorFocus<'a>(
    ArrangerFocus, u16, &'a [(usize, usize)], &'a [(usize, usize)]
);

impl<'a> Render<TuiOutput<'a>, Rect> for CursorFocus<'a> {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        let mut area = to.area;
        let Self(selected, offset, cols, rows) = *self;
        let get_track_area = |t: usize| Rect {
            x:      offset + area.x + cols[t].1 as u16 - 1,
            y:      area.y,
            width:  cols[t].0 as u16,
            height: area.height
        };
        let get_scene_area = |s: usize| Rect {
            x:      area.x,
            y:      2 + area.y + (rows[s].1 / 96) as u16,
            width:  area.width,
            height: (rows[s].0 / 96) as u16
        };
        let get_clip_area = |t: usize, s: usize| Rect {
            x:      offset + area.x + cols[t].1 as u16 - 1,
            y:      2 + area.y + (rows[s].1 / 96) as u16,
            width:  cols[t].0 as u16,
            height: (rows[s].0 / 96) as u16
        };
        let mut track_area: Option<Rect> = None;
        let mut scene_area: Option<Rect> = None;
        let mut clip_area:  Option<Rect> = None;
        let area = match selected {
            ArrangerFocus::Mix => {
                fill_bg(to.buffer, area, COLOR_BG0);
                area
            },
            ArrangerFocus::Track(t) => {
                track_area = Some(get_track_area(t));
                area
            },
            ArrangerFocus::Scene(s) => {
                scene_area = Some(get_scene_area(s));
                area
            },
            ArrangerFocus::Clip(t, s) => {
                track_area = Some(get_track_area(t));
                scene_area = Some(get_scene_area(s));
                clip_area = Some(get_clip_area(t, s));
                area
            },
        };
        if let Some(Rect { x, y, width, height }) = track_area {
            fill_fg(to.buffer, Rect { x, y, width: 1, height }, COLOR_BG5);
            fill_fg(to.buffer, Rect { x: x + width, y, width: 1, height }, COLOR_BG5);
        }
        if let Some(Rect { y, height, .. }) = scene_area {
            fill_ul(to.buffer, Rect { x: area.x, y: y - 1, width: area.width, height: 1 }, COLOR_BG5);
            fill_ul(to.buffer, Rect { x: area.x, y: y + height - 1, width: area.width, height: 1 }, COLOR_BG5);
        }
        if let Some(clip_area) = clip_area {
            fill_bg(to.buffer, clip_area, COLOR_BG0);
        } else if let Some(track_area) = track_area {
            fill_bg(to.buffer, track_area, COLOR_BG0);
        } else if let Some(scene_area) = scene_area {
            fill_bg(to.buffer, scene_area, COLOR_BG0);
        }
        Ok(area)
    }
}

struct TracksHeader<'a>(u16, &'a[(usize, usize)], &'a [Sequencer]);

impl<'a> Render<TuiOutput<'a>, Rect> for TracksHeader<'a> {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        let mut area = to.area;
        let Self(offset, track_cols, tracks) = *self;
        let Rect { y, width, .. } = area;
        for (track, (w, x)) in tracks.iter().zip(track_cols) {
            let x = *x as u16;
            if x > width {
                break
            }
            let name = track.name.read().unwrap();
            fill_bg(to.buffer, Rect { x: offset + x, y, width: *w as u16, height: 2 }, COLOR_BG1);
            name.blit(to.buffer, offset + x + 1, y, Some(Style::default().white()))?;
        }
        Ok(Some(Rect { x: area.x, y, width, height: 2 }))
    }
}

struct SceneRows<'a>(u16, &'a[(usize, usize)], &'a[(usize, usize)], &'a[Sequencer], &'a[Scene]);

impl<'a> Render<TuiOutput<'a>, Rect> for SceneRows<'a> {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        let area = to.area;
        let Self(offset, track_cols, scene_rows, tracks, scenes) = *self;
        let black = Some(Style::default().fg(Nord::SEPARATOR));
        let Rect { mut y, height, .. } = area;
        for (_, x) in track_cols.iter() {
            let x = *x as u16;
            if x > 0 {
                for y in area.y-2..y-2 {
                    "▎".blit(to.buffer, x - 1, y, black)?;
                }
            }
        }
        for (scene, (pulses, _)) in scenes.iter().zip(scene_rows) {
            //if y > height {
                //break
            //}
            let h = 1.max((pulses / 96) as u16);
            SceneRow(tracks, scene, track_cols, offset).render(&mut TuiOutput {
                buffer: to.buffer,
                area: Rect { x: area.x, y, width: area.width, height: h, }
            })?;
            y = y + h
        }
        Ok(Some(area))
    }
}

struct SceneRow<'a>(&'a[Sequencer], &'a Scene, &'a[(usize, usize)], u16);

impl<'a> Render<TuiOutput<'a>, Rect> for SceneRow<'a> {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        let mut area = to.area;
        let Self(tracks, scene, track_cols, offset) = self;
        let Rect { x, y, width, .. } = area;
        let playing = scene.is_playing(tracks);
        (if playing { "▶" } else { " " }).blit(to.buffer, x, y, None)?;
        scene.name.read().unwrap().blit(to.buffer, x + 1, y, Some(Style::default().white()))?;
        fill_bg(to.buffer, Rect { x: x, y, width: offset.saturating_sub(1), height: area.height }, COLOR_BG1);

        for (track, (w, x)) in track_cols.iter().enumerate() {
            let x = *x as u16 + offset;
            if x > width {
                break
            }

            if let (Some(track), Some(Some(clip))) = (
                tracks.get(track), scene.clips.get(track)
            ) {
                SceneClip(track, *clip).render(&mut TuiOutput {
                    buffer: to.buffer,
                    area: Rect { x, y, width: *w as u16, height: area.height, }
                })?;
            }
        }

        Ok(Some(area))
    }
}

struct SceneClip<'a>(&'a Sequencer, usize);

impl<'a> Render<TuiOutput<'a>, Rect> for SceneClip<'a> {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        let area = to.area;
        let Self(track, clip) = self;
        let style = Some(Style::default().white());
        if let Some(phrase) = track.phrases.get(*clip) {
            let phrase = phrase.read().unwrap();
            let name = phrase.name.read().unwrap();
            format!("{clip:02} {name}").blit(to.buffer, area.x + 1, area.y, style)?;
            fill_bg(to.buffer, area, if track.sequence == Some(*clip) {
                Nord::PLAYING
            } else {
                COLOR_BG1
            });
        } else {
            fill_bg(to.buffer, area, COLOR_BG0)
        }
        Ok(Some(area))
    }
}
