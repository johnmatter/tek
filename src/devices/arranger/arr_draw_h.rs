use crate::{core::*, view::*};
use super::{Arranger, arr_track::*};

pub fn draw (state: &Arranger, buf: &mut Buffer, mut area: Rect) -> Usually<Rect> {
    area.height = area.height.min((2 + state.tracks.len() * 2) as u16);
    Layered([
        &to_fill_bg(Nord::bg_lo(state.focused, state.entered)),
        &Split::right([
            &track_name_column(state),
            &track_mon_column(state),
            &track_rec_column(state),
            &track_ovr_column(state),
            &track_del_column(state),
            &track_gain_column(state),
            &track_scenes_column(state),
        ]),
    ]).render(buf, area)
}

fn track_name_column <'a> (state: &'a Arranger) -> impl Render + 'a {
    let dim    = Some(Style::default().dim());
    let yellow = Some(Style::default().yellow().bold().not_dim());
    let white  = Some(Style::default().white().bold().not_dim());
    move |buf: &mut Buffer, mut area: Rect| {
        area.width = 3 + 5.max(track_name_max_len(state.tracks.as_slice())) as u16;
        let offset = 0; // track scroll offset
        for y in 0..area.height {
            if y == 0 {
                "Mixer".blit(buf, area.x + 1, area.y + y, dim)?;
            } else if y % 2 == 0 {
                let index = (y as usize - 2) / 2 + offset;
                if let Some(track) = state.tracks.get(index) {
                    let selected = state.selected.track() == Some(index);
                    let style = if selected { yellow } else { white };
                    format!(" {index:>02} ").blit(buf, area.x, area.y + y, style)?;
                    track.name.blit(buf, area.x + 4, area.y + y, style)?;
                }
            }
        }
        Ok(area)
    }
}

fn track_mon_column <'a> (state: &'a Arranger) -> impl Render + 'a {
    let on  = Some(Style::default().not_dim().green().bold());
    let off = Some(Style::default().dim());
    move |buf: &mut Buffer, mut area: Rect| {
        area.x = area.x + 1;
        for y in 0..area.height {
            if y == 0 {
                //" MON ".blit(buf, area.x, area.y + y, style2)?;
            } else if y % 2 == 0 {
                let index = (y as usize - 2) / 2;
                if let Some(track) = state.tracks.get(index) {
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

fn track_rec_column <'a> (state: &'a Arranger) -> impl Render + 'a {
    let on  = Some(Style::default().not_dim().red().bold());
    let off = Some(Style::default().dim());
    move |buf: &mut Buffer, mut area: Rect| {
        area.x = area.x + 1;
        for y in 0..area.height {
            if y == 0 {
                //" REC ".blit(buf, area.x, area.y + y, style2)?;
            } else if y % 2 == 0 {
                let index = (y as usize - 2) / 2;
                if let Some(track) = state.tracks.get(index) {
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

fn track_ovr_column <'a> (state: &'a Arranger) -> impl Render + 'a {
    let on  = Some(Style::default().not_dim().yellow().bold());
    let off = Some(Style::default().dim());
    move |buf: &mut Buffer, mut area: Rect| {
        area.x = area.x + 1;
        for y in 0..area.height {
            if y == 0 {
                //" OVR ".blit(buf, area.x, area.y + y, style2)?;
            } else if y % 2 == 0 {
                let index = (y as usize - 2) / 2;
                if let Some(track) = state.tracks.get(index) {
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

fn track_del_column <'a> (state: &'a Arranger) -> impl Render + 'a {
    let off = Some(Style::default().dim());
    move |buf: &mut Buffer, mut area: Rect| {
        area.x = area.x + 1;
        for y in 0..area.height {
            if y == 0 {
                //" DEL ".blit(buf, area.x, area.y + y, style2)?;
            } else if y % 2 == 0 {
                let index = (y as usize - 2) / 2;
                if let Some(_) = state.tracks.get(index) {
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

fn track_gain_column <'a> (state: &'a Arranger) -> impl Render + 'a {
    let off = Some(Style::default().dim());
    move |buf: &mut Buffer, mut area: Rect| {
        area.x = area.x + 1;
        for y in 0..area.height {
            if y == 0 {
                //" GAIN ".blit(buf, area.x, area.y + y, style2)?;
            } else if y % 2 == 0 {
                let index = (y as usize - 2) / 2;
                if let Some(_) = state.tracks.get(index) {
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

fn track_scenes_column <'a> (state: &'a Arranger) -> impl Render + 'a {
    |buf: &mut Buffer, area: Rect| {
        let mut x2 = 0;
        let Rect { x, y, height, .. } = area;
        for (scene_index, scene) in state.scenes.iter().enumerate() {
            let active_scene = state.selected.scene() == Some(scene_index);
            let sep = Some(if active_scene {
                Style::default().yellow().not_dim()
            } else {
                Style::default().dim()
            });
            for y in y+1..y+height {
                "│".blit(buf, x + x2, y, sep)?;
            }
            let mut x3 = scene.name.len() as u16;
            scene.name.blit(buf, x + x2, y, sep)?;
            for (i, clip) in scene.clips.iter().enumerate() {
                let active_track = state.selected.track() == Some(i);
                if let Some(clip) = clip {
                    let y2 = y + 2 + i as u16 * 2;
                    let label = match state.tracks[i].phrases.get(*clip) {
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
    }
}
