use crate::*;

const CORNERS: Corners = Corners(NOT_DIM_GREEN);

impl Render<Tui> for TransportToolbar {
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        let area = to.area();
        let area = [area.x(), area.y(), area.w(), 2];
        let area = Split::right()
            .add_ref(&self.playing)
            .add_ref(&self.bpm)
            .add_ref(&self.quant)
            .add_ref(&self.sync)
            .add_ref(&self.clock)
            .render(to.with_rect(area))?;
        //if self.is_focused() {
            //fill_bg(buf, area, COLOR_BG0);
            //CORNERS_DIM.draw(buf, area)?;
        //}
        Ok(area)
    }
}

impl Layout<Tui> for TransportPlayPauseButton {
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        area.expect_min(10, 1)?;
        Ok(Some([area.x(), area.y(), 10, 1]))
    }
}

impl Render<Tui> for TransportPlayPauseButton {
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        let Self { value, focused } = &self;
        Layers(&[
            &focused.then_some(CORNERS),
            &Inset::W(1, Styled(match value {
                Some(TransportState::Stopped)  => Some(GRAY_DIM.bold()),
                Some(TransportState::Starting) => Some(GRAY_NOT_DIM_BOLD),
                Some(TransportState::Rolling)  => Some(WHITE_NOT_DIM_BOLD),
                _ => unreachable!(),
            }, match value {
                Some(TransportState::Rolling)  => "▶ PLAYING",
                Some(TransportState::Starting) => "READY ...",
                Some(TransportState::Stopped)  => "⏹ STOPPED",
                _ => unreachable!(),
            }))
        ]).render(to)
        //let area = to.area();
        //let [x, y, ..] = area;
        //let Self { value, focused } = &self;
        //let style = Some(match value {
            //Some(TransportState::Stopped)  => GRAY_DIM.bold(),
            //Some(TransportState::Starting) => GRAY_NOT_DIM_BOLD,
            //Some(TransportState::Rolling)  => WHITE_NOT_DIM_BOLD,
            //_ => unreachable!(),
        //});
        //let label = match value {
            //Some(TransportState::Rolling)  => "▶ PLAYING",
            //Some(TransportState::Starting) => "READY ...",
            //Some(TransportState::Stopped)  => "⏹ STOPPED",
            //_ => unreachable!(),
        //};
        //let area = to.blit(&label, x + 1, y, style)?.unwrap();
        //let area = [area.x(), area.y(), area.w() + 1, area.h() + 1];
        //if *focused {
            //let area = [area.x() - 1, area.y(), area.w() - 1, area.h() ];
            //CORNERS.draw(to)?;
            //to.fill_bg(area, COLOR_BG1);
        //}
        //Ok(Some(area))
    }
}

impl Layout<Tui> for TransportBPM {
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        area.expect_min(10, 1)?;
        Ok(Some([area.x(), area.y(), 10, 1]))
    }
}

impl Render<Tui> for TransportBPM {
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        let area = to.area();
        let [x, y, ..] = area;
        let Self { value, focused } = self;
        to.blit(&"BPM", x, y, Some(NOT_DIM))?;
        let bpm = format!("{}.{:03}", value, (value * 1000.0) % 1000.0);
        to.blit(&bpm, x, y + 1, Some(NOT_DIM_BOLD))?;
        let width = bpm.len() as u16;
        let area = [x, y, (width + 2).max(10), 2];
        if *focused {
            let area = [area.x() - 1, area.y(), area.w() - 1, area.h() ];
            CORNERS.draw(to)?;
            to.fill_bg(area, COLOR_BG1);
        }
        Ok(Some(area))
    }
}

impl Layout<Tui> for TransportQuantize {
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        area.expect_min(10, 1)?;
        Ok(Some([area.x(), area.y(), 10, 1]))
    }
}

impl Render<Tui> for TransportQuantize {
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        let [x, y, ..] = to.area();
        let Self { value, focused } = self;
        to.blit(&"QUANT", x, y, Some(NOT_DIM))?;
        let name = ppq_to_name(*value as usize);
        let width = name.len() as u16;
        to.blit(&name, x, y + 1, Some(NOT_DIM_BOLD))?;
        let area = [x, y, (width + 2).max(10), 2];
        if *focused {
            let area = [area.x() - 1, area.y(), area.w() - 1, area.h() ];
            CORNERS.draw(to)?;
            to.fill_bg(area, COLOR_BG1);
        }
        Ok(Some(area))
    }
}

impl Layout<Tui> for TransportSync {
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        area.expect_min(10, 1)?;
        Ok(Some([area.x(), area.y(), 10, 1]))
    }
}

impl Render<Tui> for TransportSync {
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        let [x, y, ..] = to.area();
        let Self { value, focused } = self;
        to.blit(&"SYNC", x, y, Some(NOT_DIM))?;
        let name = ppq_to_name(*value as usize);
        let width = name.len() as u16;
        to.blit(&name, x, y + 1, Some(NOT_DIM_BOLD))?;
        let area = [x, y, (width + 2).max(10), 2];
        if *focused {
            let area = [area.x() - 1, area.y(), area.w() - 1, area.h() ];
            CORNERS.draw(to)?;
            to.fill_bg(area, COLOR_BG1);
        }
        Ok(Some(area))
    }
}

impl Layout<Tui> for TransportClock {
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        area.expect_min(10, 1)?;
        Ok(Some([area.x(), area.y(), 20, 1]))
    }
}

impl Render<Tui> for TransportClock {
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        let [x, y, width, _] = to.area();
        let Self { frame: _frame, pulse, ppq, usecs, focused } = self;
        let (beats, pulses)    = if *ppq > 0 { (pulse / ppq, pulse % ppq) } else { (0, 0) };
        let (bars, beats)      = ((beats / 4) + 1, (beats % 4) + 1);
        let (seconds, msecs)   = (usecs / 1000000, usecs / 1000 % 1000);
        let (minutes, seconds) = (seconds / 60, seconds % 60);
        let timer = format!("{bars}.{beats}.{pulses:02}");
        to.blit(&timer, x + width - timer.len() as u16 - 1, y + 0, Some(NOT_DIM))?;
        let timer = format!("{minutes}:{seconds:02}:{msecs:03}");
        to.blit(&timer, x + width - timer.len() as u16 - 1, y + 1, Some(NOT_DIM))?;
        let area = to.area();
        let area = [area.x(), area.y(), area.w() + 1, area.h()];
        if *focused {
            let area = [area.x() - 1, area.y(), area.w(), area.h() ];
            CORNERS.draw(to)?;
            to.fill_bg(area, COLOR_BG1);
        }
        Ok(Some(area))
    }
}
