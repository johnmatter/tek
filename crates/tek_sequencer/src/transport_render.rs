use crate::*;

const CORNERS: Corners = Corners(NOT_DIM_GREEN);

render!(TransportToolbar |self, buf, area| {
    let mut area = area;
    area.height  = 2;
    let ppq      = self.ppq();
    let bpm      = self.bpm();
    let pulse    = self.pulse();
    let usecs    = self.usecs();
    let Self { quant, sync, focused, entered, .. } = self;
    fill_bg(buf, area, Nord::bg_lo(*focused, *entered));
    let active = self.focused && self.entered;
    let playing = TransportPlayPauseButton(self.playing);
    let bpm = TransportBPM(bpm, active && self.selected == TransportFocus::BPM);
    let quant = TransportQuantize(*quant, active && self.selected == TransportFocus::Quant);
    let sync = TransportSync(*sync, active && self.selected == TransportFocus::Sync);
    let clock = TransportClock(pulse, ppq, usecs);
    Split::right()
        .add_ref(&playing)
        .add_ref(&bpm)
        .add_ref(&quant)
        .add_ref(&sync)
        .add_ref(&clock)
        .render(buf, area)
});

#[derive(Copy, Clone)]
struct TransportPlayPauseButton(Option<TransportState>);

render!(TransportPlayPauseButton |self, buf, area| {
    let Rect { x, y, .. } = area;
    let gray = Style::default().gray();
    let style = Some(match self.0 {
        Some(TransportState::Stopped)  => GRAY_DIM.bold(),
        Some(TransportState::Starting) => GRAY_NOT_DIM_BOLD,
        Some(TransportState::Rolling)  => WHITE_NOT_DIM_BOLD,
        _ => unreachable!(),
    });
    let label = match self.0 {
        Some(TransportState::Rolling)  => "▶ PLAYING",
        Some(TransportState::Starting) => "READY ...",
        Some(TransportState::Stopped)  => "⏹ STOPPED",
        _ => unreachable!(),
    };
    let mut result = label.blit(buf, x + 1, y, style)?;
    result.width = result.width + 1;
    Ok(result)
});

#[derive(Copy, Clone)]
struct TransportBPM(usize, bool);

render!(TransportBPM |self, buf, area| {
    let Rect { x, y, .. } = area;
    let Self(bpm, highlight) = self;
    "BPM".blit(buf, x, y, Some(NOT_DIM))?;
    let width = format!("{}.{:03}", bpm, bpm * 1000 % 1000).blit(buf, x, y + 1, Some(NOT_DIM_BOLD))?.width;
    let area  = Rect { x, y, width: (width + 2).max(10), height: 2 };
    if *highlight {
        CORNERS.draw(buf, Rect { x: area.x - 1, ..area })?;
    }
    Ok(area)
});

#[derive(Copy, Clone)]
struct TransportQuantize(usize, bool);

render!(TransportQuantize |self, buf, area| {
    let Rect { x, y, .. } = area;
    let Self(quant, highlight) = self;
    "QUANT".blit(buf, x, y, Some(NOT_DIM))?;
    let width = ppq_to_name(*quant as usize).blit(buf, x, y + 1, Some(NOT_DIM_BOLD))?.width;
    let area  = Rect { x, y, width: (width + 2).max(10), height: 2 };
    if *highlight {
        CORNERS.draw(buf, Rect { x: area.x - 1, ..area })?;
    }
    Ok(area)
});

#[derive(Copy, Clone)]
struct TransportSync(usize, bool);

render!(TransportSync |self, buf, area| {
    let Rect { x, y, .. } = area;
    let Self(sync, highlight) = self;
    "SYNC".blit(buf, x, y, Some(NOT_DIM))?;
    let width = ppq_to_name(*sync as usize).blit(buf, x, y + 1, Some(NOT_DIM_BOLD))?.width;
    let area  = Rect { x, y, width: (width + 2).max(10), height: 2 };
    if *highlight {
        CORNERS.draw(buf, Rect { x: area.x - 1, ..area })?;
    }
    Ok(area)
});

#[derive(Copy, Clone)]
struct TransportClock(usize, usize, usize);

render!(TransportClock |self, buf, area| {
    let Rect { x, y, width, .. } = area;
    let Self(pulse, ppq, usecs) = self;
    let (beats, pulses)    = (pulse / ppq, pulse % ppq);
    let (bars, beats)      = ((beats / 4) + 1, (beats % 4) + 1);
    let (seconds, msecs)   = (usecs / 1000000, usecs / 1000 % 1000);
    let (minutes, seconds) = (seconds / 60, seconds % 60);
    let timer = format!("{bars}.{beats}.{pulses:02}");
    timer.blit(buf, x + width - timer.len() as u16 - 1, y + 0, Some(NOT_DIM))?;
    let timer = format!("{minutes}:{seconds:02}:{msecs:03}");
    timer.blit(buf, x + width - timer.len() as u16 - 1, y + 1, Some(NOT_DIM))?;
    Ok(area)
});
