use crate::{core::*, view::Split, model::App};
pub struct TransportView {
    pub playing:  TransportState,
    pub record:   bool,
    pub overdub:  bool,
    pub monitor:  bool,
    pub quant:    usize,
    pub ppq:      usize,
    pub bpm:      usize,
    pub pulse:    usize,
    pub usecs:    usize,
}
impl TransportView {
    pub fn new (app: &App) -> Self {
        Self {
            playing:  *app.playing.as_ref().unwrap_or(&TransportState::Stopped),
            monitor:  app.track().map(|t|t.1.monitoring).unwrap_or(false),
            record:   app.track().map(|t|t.1.recording).unwrap_or(false),
            overdub:  app.track().map(|t|t.1.overdub).unwrap_or(false),
            quant:    app.quant,
            ppq:      app.timebase.ppq() as usize,
            bpm:      app.timebase.bpm() as usize,
            pulse:    app.timebase.frame_to_pulse(app.playhead as f64) as usize,
            usecs:    app.timebase.frame_to_usec(app.playhead as f64) as usize,
        }
    }
}
render!(TransportView |self, buf, area| {
    let mut area = area;
    area.height = if area.width > 100 { 1 } else { 2 };
    let Self { ppq, bpm, quant, pulse, usecs, .. } = self;
    fill_bg(buf, area, Color::Rgb(20, 45, 5));
    let dim     = Style::default().dim();
    let not_dim = Style::default().not_dim();
    let red     = not_dim.red();
    let green   = not_dim.green();
    let yellow  = not_dim.yellow();
    Split::right([

        // Play/Pause button
        &|buf: &mut Buffer, Rect { x, y, .. }: Rect|{
            let style = Style::default().gray();
            let style = Some(match &self.playing {
                TransportState::Stopped  => style.dim().bold(),
                TransportState::Starting => style.not_dim().bold(),
                TransportState::Rolling  => style.not_dim().white().bold()
            });
            let label = match &self.playing {
                TransportState::Rolling  => "▶ PLAYING",
                TransportState::Starting => "READY ...",
                TransportState::Stopped  => "⏹ STOPPED",
            };
            label.blit(buf, x, y, style)
        },

        // Record button/indicator
        &|buf: &mut Buffer, Rect { x, y, .. }: Rect|{
            "⏺ REC".blit(buf, x, y, Some(if self.record { red } else { dim }))
        },

        // Overdub button/indicator
        &|buf: &mut Buffer, Rect { x, y, .. }: Rect|{
            "⏺ DUB".blit(buf, x, y, Some(if self.overdub { yellow } else { dim }))
        },

        // Monitor button/indicator
        &|buf: &mut Buffer, Rect { x, y, .. }: Rect|{
            "⏺ MON".blit(buf, x, y, Some(if self.monitor { green } else { dim }))
        },

        // Beats per minute
        &|buf: &mut Buffer, Rect { x, y, .. }: Rect|{
            "BPM".blit(buf, x, y, Some(not_dim))?;
            format!("{}.{:03}", bpm, bpm % 1).blit(buf, x + 4, y, Some(not_dim.bold()))?;
            Ok(Rect { x, y, width: 13, height: 1 })
        },

        // Quantization
        &|buf: &mut Buffer, Rect { x, y, .. }: Rect|{
            "QUANT".blit(buf, x, y, Some(not_dim))?;
            ppq_to_name(*quant).blit(buf, x + 6, y, Some(not_dim.bold()))?;
            Ok(Rect { x, y, width: 12, height: 1 })
        },

        // Clip launch sync
        &|buf: &mut Buffer, Rect { x, y, .. }: Rect|{
            "SYNC".blit(buf, x, y, Some(not_dim))?;
            "4/4".blit(buf, x + 5, y, Some(not_dim.bold()))?;
            Ok(Rect { x, y, width: 12, height: 1 })
        },

        // Clock
        &|buf: &mut Buffer, Rect { x, y, width, .. }: Rect|{
            let (beats, pulses)    = (pulse / ppq, pulse % ppq);
            let (bars, beats)      = ((beats / 4) + 1, (beats % 4) + 1);
            let (seconds, msecs)   = (usecs / 1000000, usecs / 1000 % 1000);
            let (minutes, seconds) = (seconds / 60, seconds % 60);
            let timer = format!("{minutes}:{seconds:02}:{msecs:03}  {bars}.{beats}.{pulses:02}");
            timer.blit(buf, x + width - timer.len() as u16 - 1, y, Some(Style::default().not_dim()))
        }

    ]).render(buf, area)
});
