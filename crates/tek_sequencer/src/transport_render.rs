use crate::*;

const CORNERS: Corners = Corners(NOT_DIM_GREEN);

render!(TransportToolbar |self, buf, area| {
    let mut area = area;
    area.height = 2;
    let area = Split::right()
        .add_ref(&self.playing)
        .add_ref(&self.bpm)
        .add_ref(&self.quant)
        .add_ref(&self.sync)
        .add_ref(&self.clock)
        .render(buf, area)?;
    //if self.is_focused() {
        //fill_bg(buf, area, COLOR_BG0);
        //CORNERS_DIM.draw(buf, area)?;
    //}
    Ok(area)
});

render!(TransportPlayPauseButton |self, buf, area| {
    let Rect { x, y, .. } = area;
    let Self { value, focused } = self;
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
    let mut area = label.blit(buf, x + 1, y, style)?;
    area.width = area.width + 1;
    area.height = area.height + 1;
    if *focused {
        let area = Rect { x: area.x - 1, width: area.width - 1, ..area };
        CORNERS.draw(buf, area)?;
        fill_bg(buf, area, COLOR_BG1);
    }
    Ok(area)
});

render!(TransportBPM |self, buf, area| {
    let Rect { x, y, .. } = area;
    let Self { value, focused } = self;
    "BPM".blit(buf, x, y, Some(NOT_DIM))?;
    let width = format!("{}.{:03}", value, (value * 1000.0) % 1000.0).blit(buf, x, y + 1, Some(NOT_DIM_BOLD))?.width;
    let area  = Rect { x, y, width: (width + 2).max(10), height: 2 };
    if *focused {
        let area = Rect { x: area.x - 1, width: area.width - 1, ..area };
        CORNERS.draw(buf, area)?;
        fill_bg(buf, area, COLOR_BG1);
    }
    Ok(area)
});

render!(TransportQuantize |self, buf, area| {
    let Rect { x, y, .. } = area;
    let Self { value, focused } = self;
    "QUANT".blit(buf, x, y, Some(NOT_DIM))?;
    let width = ppq_to_name(*value as usize).blit(buf, x, y + 1, Some(NOT_DIM_BOLD))?.width;
    let area  = Rect { x, y, width: (width + 2).max(10), height: 2 };
    if *focused {
        let area = Rect { x: area.x - 1, width: area.width - 1, ..area };
        CORNERS.draw(buf, area)?;
        fill_bg(buf, area, COLOR_BG1);
    }
    Ok(area)
});

render!(TransportSync |self, buf, area| {
    let Rect { x, y, .. } = area;
    let Self { value, focused } = self;
    "SYNC".blit(buf, x, y, Some(NOT_DIM))?;
    let width = ppq_to_name(*value as usize).blit(buf, x, y + 1, Some(NOT_DIM_BOLD))?.width;
    let area  = Rect { x, y, width: (width + 2).max(10), height: 2 };
    if *focused {
        let area = Rect { x: area.x - 1, width: area.width - 1, ..area };
        CORNERS.draw(buf, area)?;
        fill_bg(buf, area, COLOR_BG1);
    }
    Ok(area)
});

render!(TransportClock |self, buf, area| {
    let Rect { x, y, width, .. } = area;
    let Self { frame, pulse, ppq, usecs, focused } = self;
    let (beats, pulses)    = if *ppq > 0 { (pulse / ppq, pulse % ppq) } else { (0, 0) };
    let (bars, beats)      = ((beats / 4) + 1, (beats % 4) + 1);
    let (seconds, msecs)   = (usecs / 1000000, usecs / 1000 % 1000);
    let (minutes, seconds) = (seconds / 60, seconds % 60);
    let timer = format!("{bars}.{beats}.{pulses:02}");
    timer.blit(buf, x + width - timer.len() as u16 - 1, y + 0, Some(NOT_DIM))?;
    let timer = format!("{minutes}:{seconds:02}:{msecs:03}");
    timer.blit(buf, x + width - timer.len() as u16 - 1, y + 1, Some(NOT_DIM))?;
    let mut area = area;
    area.width = area.width + 1;
    if *focused {
        let area = Rect { x: area.x - 1, ..area };
        CORNERS.draw(buf, area)?;
        fill_bg(buf, area, COLOR_BG1);
    }
    Ok(area)
});
