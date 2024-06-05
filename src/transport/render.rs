use crate::prelude::*;
use super::{Transport, ACTIONS};

impl WidgetRef for Transport {
    fn render_ref (&self, area: Rect, buf: &mut Buffer) {
        use ratatui::{layout::*, widgets::*, style::Stylize};
        Line::from("Project:").render(area, buf);
        if let Ok(position) = self.transport.query() {
            let frame = position.pos.frame();
            let rate  = position.pos.frame_rate();
            let bbt   = position.pos.bbt().map(|mut bbt|*bbt
                .with_bpm(self.bpm)
                .with_timesig(self.timesig.0, self.timesig.1));
            Line::from("Frame:").render(area.clone().offset(Offset { x: 0, y: 1 }), buf);
            Line::from(format!("{frame}")).render(area.clone().offset(Offset { x: 0, y: 2 }), buf);
            Line::from("Rate:").render(area.clone().offset(Offset { x: 10, y: 1 }), buf);
            Line::from(match rate {
                Some(rate) => format!("{rate}Hz"),
                None       => String::from("(none)"),
            }).render(area.clone().offset(Offset { x: 10, y: 2 }), buf);
            Line::from("Time:").render(area.clone().offset(Offset { x: 20, y: 1 }), buf);
            Line::from(match rate {
                Some(rate) => format!("{:.03}", frame as f64 / rate as f64),
                None       => String::from("(none)")
            }).render(area.clone().offset(Offset { x: 20, y: 2 }), buf);
            Line::from("BPM:").render(area.clone().offset(Offset { x: 30, y: 1 }), buf);
            Line::from(match bbt {
                Some(bbt)  => format!("{:.01}", bbt.bpm),
                None       => String::from("(none)")
            }).render(area.clone().offset(Offset { x: 30, y: 2 }), buf);
            Line::from("TimeSig:").render(area.clone().offset(Offset { x: 40, y: 1 }), buf);
            Line::from(match bbt {
                Some(bbt)  => format!("{}/{}", bbt.sig_num, bbt.sig_denom),
                None       => String::from("(none)")
            }).render(area.clone().offset(Offset { x: 40, y: 2 }), buf);
            Line::from("Beat:").render(area.clone().offset(Offset { x: 50, y: 1 }), buf);
            Line::from(match bbt {
                Some(bbt)  => format!("{}.{}.{}", bbt.bar, bbt.beat, bbt.tick),
                None       => String::from("(none)")
            }).render(area.clone().offset(Offset { x: 50, y: 2 }), buf);
        }
    }
}

pub fn render (
    state:  &mut Transport,
    stdout: &mut Stdout,
    mut offset: (u16, u16)
) -> Result<(), Box<dyn Error>> {
    let move_to = |col, row| MoveTo(offset.0 + col, offset.1 + row);
    stdout.queue(move_to( 1, 0))?.queue(
        Print("Project: ")
    )?.queue(move_to(10, 0))?.queue(
        PrintStyledContent(state.title.clone().white().bold())
    )?;

    if let Ok(position) = state.transport.query() {
        let frame = position.pos.frame();
        let rate  = position.pos.frame_rate();
        let bbt   = position.pos.bbt().map(|mut bbt|*bbt
            .with_bpm(state.bpm)
            .with_timesig(state.timesig.0, state.timesig.1));
        stdout
            .queue(move_to( 1, 1))?.queue(Print("Frame: "))?
            .queue(move_to( 1, 2))?.queue(
                PrintStyledContent(
                    format!("{frame}").white().bold(),
                ))?
            .queue(move_to(11, 1))?.queue(Print("Rate: "))?
            .queue(move_to(11, 2))?.queue(
                PrintStyledContent(match rate {
                    Some(rate) => format!("{rate}Hz"),
                    None       => String::from("(none)"),
                }.white().bold())
            )?
            .queue(move_to(20, 1))?.queue(Print("Time: "))?
            .queue(move_to(20, 2))?.queue(
                PrintStyledContent(match rate {
                    Some(rate) => format!("{:.03}", frame as f64 / rate as f64),
                    None       => String::from("(none)")
                }.white().bold())
            )?
            .queue(move_to(30, 1))?.queue(Print("BPM: "))?
            .queue(move_to(30, 2))?.queue(
                PrintStyledContent(match bbt {
                    Some(bbt)  => format!("{:.01}", bbt.bpm),
                    None       => String::from("(none)")
                }.white().bold())
            )?
            .queue(move_to(39, 1))?.queue(Print("Timesig: "))?
            .queue(move_to(39, 2))?.queue(
                PrintStyledContent(match bbt {
                    Some(bbt)  => format!("{}/{}", bbt.sig_num, bbt.sig_denom),
                    None       => String::from("(none)")
                }.white().bold())
            )?
            .queue(move_to(50, 1))?.queue(Print("Beat: "))?
            .queue(move_to(50, 2))?.queue(
                PrintStyledContent(match bbt {
                    Some(bbt)  => format!("{}.{}.{}", bbt.bar, bbt.beat, bbt.tick),
                    None       => String::from("(none)")
                }.white().bold())
            )?;
    }
    Ok(())
}
