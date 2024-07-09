use crate::core::*;
use crate::view::*;
use crate::model::*;

pub struct ChainView<'a> {
    pub focused:  bool,
    pub track:    Option<&'a Track>,
    pub vertical: bool,
}

impl<'a> ChainView<'a> {
    pub fn horizontal (app: &'a App) -> Self {
        Self::new(app, false)
    }
    pub fn vertical (app: &'a App) -> Self {
        Self::new(app, true)
    }
    pub fn new (app: &'a App, vertical: bool) -> Self {
        Self {
            vertical,
            focused:  app.section == AppSection::Chain,
            track:    match app.track_cursor {
                0 => None,
                _ => app.tracks.get(app.track_cursor - 1)
            },
        }
    }
}

impl<'a> Render for ChainView<'a> {
    fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let style = Some(if self.focused {
            Style::default().green().dim()
        } else {
            Style::default().dim()
        });
        let Rect { x, y, width, height } = area;
        if self.track.is_none() {
            let label = "No track selected";
            label.blit(
                buf,
                x + (width - label.len() as u16) / 2,
                y + height / 2,
                Some(Style::default().dim().bold())
            );
        }
        fill_bg(buf, area, if self.focused {
            Color::Rgb(20, 45, 5)
        } else {
            Color::Reset
        });
        //lozenge_left(buf, x, y, height, style);
        let (area, _plugins) = if self.track.is_some() {
            if self.vertical {
                self.draw_as_column(buf, area, style)?
            } else {
                self.draw_as_row(buf, area, style)?
            }
        } else {
            (area, vec![])
        };
        //lozenge_right(buf, x + width - 1, y, height, style);
        Ok(area)
    }
}

impl<'a> ChainView<'a> {
    pub fn draw_as_row (
        &self, buf: &mut Buffer, area: Rect, style: Option<Style>
    ) -> Usually<(Rect, Vec<Rect>)> {
        let Rect { mut x, y, width, height } = area;
        let mut h = 3u16;
        let mut frames = vec![];
        let track = self.track.as_ref().unwrap();
        for (i, device) in track.devices.iter().enumerate() {
            let x2 = 0u16;
            let _y2 = 1u16;
            //for port in device.midi_ins()?.iter() {
                //port.blit(buf, x, y + y2, Some(Style::default()));
                //x2 = x2.max(port.len() as u16);
                //y2 = y2 + 1;
            //}
            //for port in device.audio_ins()?.iter() {
                //port.blit(buf, x, y + y2, Some(Style::default()));
                //x2 = x2.max(port.len() as u16);
                //y2 = y2 + 1;
            //}
            let width = width.saturating_sub(x).saturating_sub(x2);
            let frame = device.state.read().unwrap()
                .render(buf, Rect { x: x + x2, y, width, height })?;
            let style = if i == track.device {
                Some(if self.focused {
                    Style::default().green().bold().not_dim()
                } else {
                    Style::default().green().dim()
                })
            } else {
                style
            };
            lozenge_left(buf, x + x2, y, frame.height, style);
            lozenge_right(buf, x + x2 + frame.width - 1, y, frame.height, style);
            //let mut y2 = 1u16;
            //for port in device.midi_outs()?.iter() {
                //port.blit(buf, x + x2 + frame.width, y + y2, Some(Style::default()));
                //x2 = x2.max(port.len() as u16);
                //y2 = y2 + 1;
            //}
            //for port in device.audio_outs()?.iter() {
                //port.blit(buf, x + x2 + frame.width, y + y2, Some(Style::default()));
                //x2 = x2.max(port.len() as u16);
                //y2 = y2 + 1;
            //}
            frames.push(frame);
            h = h.max(frame.height);
            x = x + frame.width;
        }
        let label = "[Add device…]";
        label.blit(buf, x + 1, area.y + 1, Some(Style::default().dim()));
        x = x + 1 + label.len() as u16 + 1;
        Ok((Rect { x: area.x, y: area.y, width: x, height: h }, frames))
    }

    pub fn draw_as_column (
        &self, buf: &mut Buffer, area: Rect, selected: Option<Style>
    ) -> Usually<(Rect, Vec<Rect>)> {
        let Rect { x, mut y, width, height } = area;
        let mut w = 0u16;
        let mut frames = vec![];
        let track = self.track.as_ref().unwrap();
        for (_i, device) in track.devices.iter().enumerate() {
            //let midi_ins    = device.midi_ins()?;
            //let midi_outs   = device.midi_outs()?;
            //let audio_ins   = device.audio_ins()?;
            //let audio_outs  = device.audio_outs()?;
            let device      = device.state.read().unwrap();
            //let style_midi  = Style::default().black().bold().on_green();
            //let style_audio = Style::default().black().bold().on_red();
            //y = y + midi_ins.len() as u16;
            let frame = device.render(buf, Rect {
                x, y, width, height: height.saturating_sub(y)
            })?;
            frames.push(frame);
            w = w.max(frame.width);
            y = y + frame.height;
            //y = y - midi_ins.len() as u16;
            //for port in midi_ins.iter() {
                //buf.set_string(x + frame.width - 10, y, &format!(" <i> MIDI {} ", port.name()?), style_midi);
                //y = y + 1;
            //}
            //y = y - audio_ins.len() as u16;
            //for port in audio_ins.iter() {
                //buf.set_string(x + frame.width - 10, y, &format!(" <i> MIDI {} ", port.name()?), style_audio);
                //y = y + 1;
            //}
            //y = y + frame.height - 1;
            //y = y + midi_outs.len() as u16;
            //for port in midi_outs.iter() {
                //buf.set_string(x + 2, y, &format!(" <o> MIDI {} ", port.name()?), style_midi);
                //y = y + 1;
            //}
            //y = y + audio_outs.len() as u16;
            //for port in audio_outs.iter() {
                //buf.set_string(x + 2, y, &format!(" <o> Audio {} ", port.name()?), style_audio);
                //y = y + 1;
            //}
        }
        if frames.len() > 0 {
            draw_box_styled(buf, frames[track.device], selected);
        }
        Ok((Rect { x, y: area.y, width: w, height: y - area.y }, frames))

        //let area = Rect { x, y, width: 40, height: 30 };
        //let mut y = area.y;
        //buf.set_string(area.x, y, "│", Style::default().black());
        //buf.set_string(area.x + area.width - 1, y, "│", Style::default().black());
        //buf.set_string(area.x + 2, y, "Input...", Style::default().dim());
        //let mut x = 0u16;
        //for (i, device) in state.items.iter().enumerate() {
            //let result = device.render(buf, Rect {
                //x: area.x,
                //y,
                //width: area.width,
                //height: 21//area.height.saturating_sub(y)
            //})?;
            //if i == state.focus {
                //if state.focused {
                    //draw_box_styled(buf, result, Some(Style::default().green().not_dim()))
                //} else {
                    //draw_box_styled_dotted(buf, result, Some(Style::default().green().dim()))
                //};
            //};
            ////let result = Rect { x: 0, y: 0, width: result.width, height: 21 };
            //x = x.max(result.width);
            //y = y + result.height;
            ////y = y + 1;
            //buf.set_string(area.x, y, "│", Style::default().black());
            //buf.set_string(area.x + area.width - 1, y, "│", Style::default().black());
            //buf.set_string(area.x + 2, y, "      Patch in ┐ │ └ Patch out", Style::default().dim());
            //y = y + 1;
            ////buf.set_string(area.x, y, format!("{y}---BOT---"), Style::default().red());
            ////buf.set_string(area.x + area.width - 1, area.y + 1, "│", Style::default().black());
            ////buf.set_string(area.x + 2, y, "Patch...", Style::default().dim());
        //}
        //Ok(draw_box(buf, Rect {
            //x: area.x,
            //y: area.y,
            //width:  area.width,
            //height: y - area.y,
        //}))
    }

}

//pub fn render (state: &Chain, buf: &mut Buffer, area: Rect)
    //-> Usually<Rect>
//{
    //let Rect { x, y, .. } = area;
    //let selected = Some(if state.focused {
        //Style::default().green().not_dim()
    //} else {
        //Style::default().green().dim()
    //});
    //let result = match state.view {
        //ChainViewMode::Hidden => Rect { x, y, width: 0, height: 0 },
        //ChainViewMode::Compact => {
            //let area = Rect { x, y, width: (state.name.len() + 4) as u16, height: 3 };
            //buf.set_string(area.x + 2, area.y + 1, &state.name, Style::default());
            //draw_box_styled(buf, area, selected)
        //},
        //ChainViewMode::Row => {
            //draw_box_styled(buf, area, selected);
            //let (area, _) = Row::draw(buf, area, &state.items, 0)?;
            //area
        //},
        //ChainViewMode::Column => {
            //draw_as_column(state, buf, area, selected)?
        //},
    //};
    //Ok(result)
//}

//pub enum ChainViewMode {
    //Hidden,
    //Compact,
    //Row,
    //Column,
//}
