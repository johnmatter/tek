use crate::core::*;
use crate::layout::*;

pub fn draw_timer (buf: &mut Buffer, x: u16, y: u16, timebase: &Arc<Timebase>, frame: usize) {
    let ppq = timebase.ppq() as usize;

    let pulse = timebase.frames_pulses(frame as f64) as usize;
    let (beats, pulses) = (pulse / ppq, pulse % ppq);
    let (bars, beats)   = (beats / 4, beats % 4);

    let usecs = timebase.frames_usecs(frame as f64) as usize;
    let (seconds, msecs)   = (usecs / 1000000, usecs / 1000 % 1000);
    let (minutes, seconds) = (seconds / 60, seconds % 60);

    let timer = format!("{minutes}:{seconds:02}:{msecs:03}  {}.{}.{pulses:02}",
        bars as usize + 1,
        beats as usize + 1
    );
    timer.blit(buf, x - timer.len() as u16, y, Some(Style::default().not_dim()));
}
pub fn draw_play_stop (buf: &mut Buffer, x: u16, y: u16, state: &TransportState) {
    let style = Style::default().gray();
    match state {
        TransportState::Rolling  => "▶ PLAYING",
        TransportState::Starting => "READY ...",
        TransportState::Stopped  => "⏹ STOPPED",
    }.blit(buf, x, y, Some(match state {
        TransportState::Stopped  => style.dim().bold(),
        TransportState::Starting => style.not_dim().bold(),
        TransportState::Rolling  => style.not_dim().white().bold()
    }));
}
pub fn draw_rec (buf: &mut Buffer, x: u16, y: u16, on: bool) {
    "⏺ REC".blit(buf, x, y, Some(if on {
        Style::default().bold().red()
    } else {
        Style::default().bold().dim()
    }))
}
pub fn draw_dub (buf: &mut Buffer, x: u16, y: u16, on: bool) {
    "⏺ DUB".blit(buf, x, y, Some(if on {
        Style::default().bold().yellow()
    } else {
        Style::default().bold().dim()
    }))
}
pub fn draw_mon (buf: &mut Buffer, x: u16, y: u16, on: bool) {
    "⏺ MON".blit(buf, x, y, Some(if on {
        Style::default().bold().green()
    } else {
        Style::default().bold().dim()
    }))
}
pub fn draw_bpm (buf: &mut Buffer, x: u16, y: u16, bpm: usize) {
    let style = Style::default().not_dim();
    "BPM"
        .blit(buf, x, y, Some(style));
    format!("{:03}.{:03}", bpm / 1000, bpm % 1000)
        .blit(buf, x + 4, y, Some(style.bold()));
    "SYNC"
        .blit(buf, x + 13, y, Some(style));
    "4/4"
        .blit(buf, x + 18, y, Some(style.bold()));
    "QUANT"
        .blit(buf, x + 23, y, Some(style));
    "1/16"
        .blit(buf, x + 29, y, Some(style.bold()));
}

pub struct Transport {
    name: String,
    /// Holds info about bpm
    timebase: Arc<Timebase>,

    transport: ::jack::Transport,
}

impl Transport {
    pub fn new (name: &str, timebase: &Arc<Timebase>) -> Result<DynamicDevice<Self>, Box<dyn Error>> {
        let (client, _) = Client::new(name, ClientOptions::NO_START_SERVER)?;
        let transport = client.transport();
        DynamicDevice::new(render, handle, process, Self {
            name: name.into(), timebase: timebase.clone(), transport
        }).activate(client)
    }

    pub fn play_from_start_or_stop_and_rewind (&mut self) {
    }

    pub fn play_or_pause (&mut self) -> Result<(), Box<dyn Error>> {
        match self.transport.query_state()? {
            TransportState::Stopped => self.play(),
            TransportState::Rolling => self.stop(),
            _ => Ok(())
        }
    }

    pub fn play (&mut self) -> Result<(), Box<dyn Error>> {
        Ok(self.transport.start()?)
    }

    pub fn stop (&mut self) -> Result<(), Box<dyn Error>> {
        Ok(self.transport.stop()?)
    }

    pub fn timebase (&self) -> Arc<Timebase> {
        self.timebase.clone()
    }
}

pub fn process (_: &mut Transport, _: &Client, _: &ProcessScope) -> Control {
    Control::Continue
}

pub fn handle (_: &mut Transport, _: &AppEvent) -> Usually<bool> {
    Ok(false)
}

pub fn render (state: &Transport, buf: &mut Buffer, mut area: Rect)
    -> Usually<Rect>
{
    //area.x = area.width.saturating_sub(80) / 2;
    //area.width = area.width.min(80);
    area.height = 3;
    draw_box(buf, area);
    let label = Style::default().white().not_dim();
    let border = Style::default().gray().dim();
    let mut x = 2;
    for button in [
        "PLAY",
        "STOP",
        "REC",
        "DUB",
        &format!("BPM {:03}.{:03}",
            state.timebase.bpm() / 1000.0,
            state.timebase.bpm() % 1000.0,
        ),
        "0.0+00",
        "0:00.000",
    ].iter() {
        buf.set_string(area.x + x, area.y + 1, button, label);
        x = x + button.len() as u16 + 1;
        buf.set_string(area.x + x, area.y + 1,  "│", border);
        x = x + 2;
    }
    Ok(area)
}
