use crate::*;

const CORNERS: Corners = Corners(NOT_DIM_GREEN);

impl Render<Tui> for TransportToolbar {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        let mut area = to.area();
        area.height = 2;
        let area = Split::right()
            .add_ref(&self.playing)
            .add_ref(&self.bpm)
            .add_ref(&self.quant)
            .add_ref(&self.sync)
            .add_ref(&self.clock)
            .render(to)?;
        //if self.is_focused() {
            //fill_bg(buf, area, COLOR_BG0);
            //CORNERS_DIM.draw(buf, area)?;
        //}
        Ok(area)
    }
}

impl Render<Tui> for TransportPlayPauseButton {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        let area = to.area();
        let Rect { x, y, .. } = area;
        let Self { value, focused } = &self;
        let style = Some(match value {
            Some(TransportState::Stopped)  => GRAY_DIM.bold(),
            Some(TransportState::Starting) => GRAY_NOT_DIM_BOLD,
            Some(TransportState::Rolling)  => WHITE_NOT_DIM_BOLD,
            _ => unreachable!(),
        });
        let label = match value {
            Some(TransportState::Rolling)  => "▶ PLAYING",
            Some(TransportState::Starting) => "READY ...",
            Some(TransportState::Stopped)  => "⏹ STOPPED",
            _ => unreachable!(),
        };
        let mut area = to.blit(&label, x + 1, y, style)?.unwrap();
        area.width = area.width + 1;
        area.height = area.height + 1;
        if *focused {
            let area = Rect { x: area.x - 1, width: area.width - 1, ..area };
            CORNERS.draw(to)?;
            to.fill_bg(area, COLOR_BG1);
        }
        Ok(Some(area))
    }
}

impl Render<Tui> for TransportBPM {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        let area = to.area();
        let Rect { x, y, .. } = area;
        let Self { value, focused } = self;
        to.blit(&"BPM", x, y, Some(NOT_DIM))?;
        let bpm = format!("{}.{:03}", value, (value * 1000.0) % 1000.0);
        to.blit(&bpm, x, y + 1, Some(NOT_DIM_BOLD))?;
        let width = bpm.len() as u16;
        let area  = Rect { x, y, width: (width + 2).max(10), height: 2 };
        if *focused {
            let area = Rect { x: area.x - 1, width: area.width - 1, ..area };
            CORNERS.draw(to)?;
            to.fill_bg(area, COLOR_BG1);
        }
        Ok(Some(area))
    }
}

impl Render<Tui> for TransportQuantize {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        let Rect { x, y, .. } = to.area();
        let Self { value, focused } = self;
        to.blit(&"QUANT", x, y, Some(NOT_DIM))?;
        let name = ppq_to_name(*value as usize);
        let width = name.len() as u16;
        to.blit(&name, x, y + 1, Some(NOT_DIM_BOLD))?;
        let area  = Rect { x, y, width: (width + 2).max(10), height: 2 };
        if *focused {
            let area = Rect { x: area.x - 1, width: area.width - 1, ..area };
            CORNERS.draw(to)?;
            to.fill_bg(area, COLOR_BG1);
        }
        Ok(Some(area))
    }
}

impl Render<Tui> for TransportSync {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        let Rect { x, y, .. } = to.area();
        let Self { value, focused } = self;
        to.blit(&"SYNC", x, y, Some(NOT_DIM))?;
        let name = ppq_to_name(*value as usize);
        let width = name.len() as u16;
        to.blit(&name, x, y + 1, Some(NOT_DIM_BOLD))?;
        let area  = Rect { x, y, width: (width + 2).max(10), height: 2 };
        if *focused {
            let area = Rect { x: area.x - 1, width: area.width - 1, ..area };
            CORNERS.draw(to)?;
            to.fill_bg(area, COLOR_BG1);
        }
        Ok(Some(area))
    }
}

impl Render<Tui> for TransportClock {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        let Rect { x, y, width, .. } = to.area();
        let Self { frame: _frame, pulse, ppq, usecs, focused } = self;
        let (beats, pulses)    = if *ppq > 0 { (pulse / ppq, pulse % ppq) } else { (0, 0) };
        let (bars, beats)      = ((beats / 4) + 1, (beats % 4) + 1);
        let (seconds, msecs)   = (usecs / 1000000, usecs / 1000 % 1000);
        let (minutes, seconds) = (seconds / 60, seconds % 60);
        let timer = format!("{bars}.{beats}.{pulses:02}");
        to.blit(&timer, x + width - timer.len() as u16 - 1, y + 0, Some(NOT_DIM))?;
        let timer = format!("{minutes}:{seconds:02}:{msecs:03}");
        to.blit(&timer, x + width - timer.len() as u16 - 1, y + 1, Some(NOT_DIM))?;
        let mut area = to.area();
        area.width = area.width + 1;
        if *focused {
            let area = Rect { x: area.x - 1, ..area };
            CORNERS.draw(to)?;
            to.fill_bg(area, COLOR_BG1);
        }
        Ok(Some(area))
    }
}
