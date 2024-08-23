use crate::*;

/// Draw arranger with 1 row per scene.
pub fn draw_compact_1 (state: &Arranger, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
    let track_cols = track_clip_name_lengths(state.tracks.as_slice());
    let scene_rows = (0..=state.scenes.len()).map(|i|(96, 96*i)).collect::<Vec<_>>();
    draw(state, buf, area, track_cols.as_slice(), scene_rows.as_slice())
}

/// Draw arranger with 2 rows per scene.
pub fn draw_compact_2 (state: &Arranger, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
    let track_cols = track_clip_name_lengths(state.tracks.as_slice());
    let scene_rows = (0..=state.scenes.len()).map(|i|(192, 192*i)).collect::<Vec<_>>();
    draw(state, buf, area, track_cols.as_slice(), scene_rows.as_slice())
}

/// Draw arranger with number of rows per scene corresponding to duration of scene.
pub fn draw_expanded (state: &Arranger, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
    let track_cols = track_clip_name_lengths(state.tracks.as_slice());
    let scene_rows = scene_ppqs(state.tracks.as_slice(), state.scenes.as_slice());
    draw(state, buf, area, track_cols.as_slice(), scene_rows.as_slice())
}

pub fn draw (
    state: &Arranger,
    buf: &mut Buffer,
    mut area: Rect,
    cols: &[(usize, usize)],
    rows: &[(usize, usize)],
) -> Usually<Rect> {
    area.height = 2 + (rows[rows.len() - 1].1 / 96) as u16;
    let offset = 3 + scene_name_max_len(state.scenes.as_ref()) as u16;
    let Arranger { focus_sequencer, focused, entered, selected, .. } = *state;
    let tracks = state.tracks.as_ref();
    let scenes = state.scenes.as_ref();
    Layered::new()
        //.add_ref(&FillBg(Color::Rgb(30, 33, 36)))//COLOR_BG1))//bg_lo(state.focused, state.entered)))
        .add_ref(&ColumnSeparators(offset, cols))
        .add_ref(&RowSeparators(rows))
        .add_ref(&CursorFocus(focus_sequencer, focused, entered, selected, offset, cols, rows))
        .add_ref(&Split::down()
            .add_ref(&TracksHeader(offset, cols, tracks))
            .add_ref(&SceneRows(offset, cols, rows, tracks, scenes)))
        .render(buf, area)
}

struct ColumnSeparators<'a>(u16, &'a [(usize, usize)]);

impl<'a> Render for ColumnSeparators<'a> {
    fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let Self(offset, cols) = self;
        let style = Some(Style::default().fg(Nord::SEPARATOR));
        for (_, x) in cols.iter() {
            let x = offset + area.x + *x as u16 - 1;
            for y in area.y..area.height+area.y {
                "▎".blit(buf, x, y, style)?;
            }
        }
        Ok(area)
    }
}

struct RowSeparators<'a>(&'a [(usize, usize)]);

impl<'a> Render for RowSeparators<'a> {
    fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let Self(rows) = self;
        for (_, y) in rows.iter() {
            let y = area.y + (*y / 96) as u16 + 1;
            if y >= buf.area.height {
                break
            }
            for x in area.x..area.width+area.y-2 {
                let cell = buf.get_mut(x, y);
                cell.modifier = Modifier::UNDERLINED;
                cell.underline_color = Nord::SEPARATOR;
            }
        }
        Ok(area)
    }
}

struct CursorFocus<'a>(
    bool, bool, bool, ArrangerFocus, u16, &'a [(usize, usize)], &'a [(usize, usize)]
);

impl<'a> Render for CursorFocus<'a> {
    fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let Self(focus_sequencer, focused, entered, selected, offset, cols, rows) = *self;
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
            ArrangerFocus::Mix => if focused && entered && selected == ArrangerFocus::Mix {
                fill_bg(buf, area, COLOR_BG0);
                area
            } else {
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
            fill_fg(buf, Rect { x, y, width: 1, height }, COLOR_BG5);
            fill_fg(buf, Rect { x: x + width, y, width: 1, height }, COLOR_BG5);
        }
        if let Some(Rect { y, height, .. }) = scene_area {
            fill_ul(buf, Rect { x: area.x, y: y - 1, width: area.width, height: 1 }, COLOR_BG5);
            fill_ul(buf, Rect { x: area.x, y: y + height - 1, width: area.width, height: 1 }, COLOR_BG5);
        }
        if let Some(clip_area) = clip_area {
            fill_bg(buf, clip_area, COLOR_BG0);
        } else if let Some(track_area) = track_area {
            fill_bg(buf, track_area, COLOR_BG0);
        } else if let Some(scene_area) = scene_area {
            fill_bg(buf, scene_area, COLOR_BG0);
        }
        if !focus_sequencer {
            Corners(Style::default().green().not_dim()).draw(buf, area)?;
        }
        Ok(area)
    }
}

struct TracksHeader<'a>(u16, &'a[(usize, usize)], &'a [Sequencer]);

impl<'a> Render for TracksHeader<'a> {
    fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let Self(offset, track_cols, tracks) = *self;
        let Rect { y, width, .. } = area;
        for (track, (w, x)) in tracks.iter().zip(track_cols) {
            let x = *x as u16;
            if x > width {
                break
            }
            let name = track.name.read().unwrap();
            fill_bg(buf, Rect { x: offset + x, y, width: *w as u16, height: 2 }, COLOR_BG1);
            name.blit(buf, offset + x + 1, y, Some(Style::default().white()))?;
        }
        Ok(Rect { x: area.x, y, width, height: 2 })
    }
}

struct SceneRows<'a>(u16, &'a[(usize, usize)], &'a[(usize, usize)], &'a[Sequencer], &'a[Scene]);

impl<'a> Render for SceneRows<'a> {
    fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let Self(offset, track_cols, scene_rows, tracks, scenes) = *self;
        let black = Some(Style::default().fg(Nord::SEPARATOR));
        let Rect { mut y, height, .. } = area;
        for (_, x) in track_cols.iter() {
            let x = *x as u16;
            if x > 0 {
                for y in area.y-2..y-2 {
                    "▎".blit(buf, x - 1, y, black)?;
                }
            }
        }
        for (scene, (pulses, _)) in scenes.iter().zip(scene_rows) {
            //if y > height {
                //break
            //}
            let h = 1.max((pulses / 96) as u16);
            SceneRow(tracks, scene, track_cols, offset).render(buf, Rect {
                x: area.x,
                y,
                width: area.width,
                height: h,//.min(area.height - y)
            })?;
            y = y + h
        }
        Ok(area)
    }
}

struct SceneRow<'a>(&'a[Sequencer], &'a Scene, &'a[(usize, usize)], u16);

impl<'a> Render for SceneRow<'a> {
    fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let Self(tracks, scene, track_cols, offset) = self;
        let Rect { x, y, width, .. } = area;
        let playing = scene.is_playing(tracks);
        (if playing { "▶" } else { " " }).blit(buf, x, y, None)?;
        scene.name.read().unwrap().blit(buf, x + 1, y, Some(Style::default().white()))?;
        fill_bg(buf, Rect { x: x, y, width: offset.saturating_sub(1), height: 2 }, COLOR_BG1);

        for (track, (w, x)) in track_cols.iter().enumerate() {
            let x = *x as u16 + offset;
            if x > width {
                break
            }

            if let (Some(track), Some(Some(clip))) = (
                tracks.get(track), scene.clips.get(track)
            ) {
                let area = Rect { x, y, width: *w as u16, height: area.height, };
                SceneClip(track, *clip).render(buf, area)?;
            }
        }

        Ok(area)
    }
}

struct SceneClip<'a>(&'a Sequencer, usize);

impl<'a> Render for SceneClip<'a> {
    fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let Self(track, clip) = self;
        let style = Some(Style::default().white());
        if let Some(phrase) = track.phrases.get(*clip) {
            let phrase = phrase.read().unwrap();
            let name = phrase.name.read().unwrap();
            format!("{clip:02} {name}").blit(buf, area.x + 1, area.y, style)?;
            fill_bg(buf, area, if track.sequence == Some(*clip) {
                Nord::PLAYING
            } else {
                COLOR_BG1
            });
        } else {
            fill_bg(buf, area, COLOR_BG0)
        }
        Ok(area)
    }
}
