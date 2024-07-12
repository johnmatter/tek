use crate::{core::*,view::*,model::{App, AppSection}};
pub struct TransportView {
    focused:  bool,
    entered:  bool,
    playing:  TransportState,
    quant:    usize,
    ppq:      usize,
    bpm:      usize,
    pulse:    usize,
    usecs:    usize,
}
impl TransportView {
    pub fn new (app: &App) -> Self {
        Self {
            focused:  app.section == AppSection::Transport,
            entered:  app.entered,
            playing:  *app.playing.as_ref().unwrap_or(&TransportState::Stopped),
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
    area.height = 2;
    let Self { ppq, bpm, quant, pulse, usecs, .. } = self;

    fill_bg(buf, area, Nord::bg_lo(self.focused, self.entered));

    let gray         = Style::default().gray();
    let not_dim      = Style::default().not_dim();
    let not_dim_bold = not_dim.bold();

    let area = Split::right([

        // Play/Pause button
        &|buf: &mut Buffer, Rect { x, y, .. }: Rect|{
            let style = Some(match &self.playing {
                TransportState::Stopped  => gray.dim().bold(),
                TransportState::Starting => gray.not_dim().bold(),
                TransportState::Rolling  => gray.not_dim().white().bold()
            });
            let label = match &self.playing {
                TransportState::Rolling  => "▶ PLAYING",
                TransportState::Starting => "READY ...",
                TransportState::Stopped  => "⏹ STOPPED",
            };
            let mut result = label.blit(buf, x + 1, y, style)?;
            result.width = result.width + 1;
            Ok(result)
        },

        // Beats per minute
        &|buf: &mut Buffer, Rect { x, y, .. }: Rect|{
            "BPM".blit(buf, x, y, Some(not_dim))?;
            let width = format!("{}.{:03}", bpm, bpm % 1).blit(buf, x, y + 1, Some(not_dim_bold))?.width;
            Ok(Rect { x, y, width: (width + 2).max(10), height: 2 })
        },

        // Quantization
        &|buf: &mut Buffer, Rect { x, y, .. }: Rect|{
            "QUANT".blit(buf, x, y, Some(not_dim))?;
            let width = ppq_to_name(*quant).blit(buf, x, y + 1, Some(not_dim_bold))?.width;
            Ok(Rect { x, y, width: (width + 2).max(10), height: 2 })
        },

        // Clip launch sync
        &|buf: &mut Buffer, Rect { x, y, .. }: Rect|{
            "SYNC".blit(buf, x, y, Some(not_dim))?;
            let width = "4/4".blit(buf, x, y + 1, Some(not_dim_bold))?.width;
            Ok(Rect { x, y, width: (width + 2).max(10), height: 2 })
        },

        // Clock
        &|buf: &mut Buffer, Rect { x, y, width, .. }: Rect|{
            let (beats, pulses)    = (pulse / ppq, pulse % ppq);
            let (bars, beats)      = ((beats / 4) + 1, (beats % 4) + 1);
            let (seconds, msecs)   = (usecs / 1000000, usecs / 1000 % 1000);
            let (minutes, seconds) = (seconds / 60, seconds % 60);
            let timer = format!("{minutes}:{seconds:02}:{msecs:03}  {bars}.{beats}.{pulses:02}");
            timer.blit(buf, x + width - timer.len() as u16 - 1, y, Some(not_dim))
        }

    ]).render(buf, area)?;

    Ok(if self.focused && self.entered {
        Corners(Style::default().green().not_dim()).draw(buf, area)?
    } else {
        area
    })
});

        // Record button/indicator
        //&|buf: &mut Buffer, Rect { x, y, .. }: Rect|{
            //"⏺ REC".blit(buf, x, y, Some(if self.record { red } else { dim }))
        //},

        //// Overdub button/indicator
        //&|buf: &mut Buffer, Rect { x, y, .. }: Rect|{
            //"⏺ DUB".blit(buf, x, y, Some(if self.overdub { yellow } else { dim }))
        //},

        //// Monitor button/indicator
        //&|buf: &mut Buffer, Rect { x, y, .. }: Rect|{
            //"⏺ MON".blit(buf, x, y, Some(if self.monitor { green } else { dim }))
        //},
