use crate::prelude::*;

pub struct Transport {
    name:      String,
    transport: ::jack::Transport,
    timesig:   (f32, f32),
    bpm:       f64,
}

impl Transport {
    pub fn new (name: &str) -> Result<DynamicDevice<Self>, Box<dyn Error>> {
        let (client, _) = Client::new(name, ClientOptions::NO_START_SERVER)?;
        Ok(DynamicDevice::new(render, handle, process, Self {
            name:      name.into(),
            transport: client.transport(),
            timesig:   (4.0, 4.0),
            bpm:       113.0,
        }))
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
}

pub fn process (state: &mut Transport, client: &Client, scope: &ProcessScope) -> Control {
    Control::Continue
}

pub fn render (state: &Transport, buf: &mut Buffer, mut area: Rect)
    -> Usually<Rect>
{
    area.x = area.width.saturating_sub(80) / 2;
    area.width = area.width.min(80);
    area.height = 5;
    //draw_box(buf, area);
    let label = Style::default().white().not_dim();
    let border = Style::default().gray().dim();
    let mut x = 2;
    for button in [
        "PLAY",
        "STOP",
        "REC",
        "DUB",
        "0.0.00",
        "0:00.000",
        &format!("BPM {:03}.{:03}",
            state.bpm as u64,
            ((state.bpm % 1.0) * 1000.0) as u64
        )
    ].iter() {
        buf.set_string(area.x + x, area.y + 2, button, label);
        x = x + button.len() as u16 + 1;
        buf.set_string(area.x + x, area.y + 1,  "│", border);
        buf.set_string(area.x + x, area.y + 2,  "│", border);
        buf.set_string(area.x + x, area.y + 3,  "│", border);
        x = x + 2;
    }
    //buf.set_string(area.x, area.y + 5,  "Witty Gerbil - Sha Na Na", label.bold());
    //&format!("            │ 00:00.00 / 00:00.00"), style);
    //draw_leaf(buf, area, 1, 0, "REC");
    //draw_leaf(buf, area, 1, 5, "DUB");
    //draw_leaf(buf, area, 1, 10, "STOP");
    //draw_leaf(buf, area, 1, 16, "PLAY/PAUSE");
    //draw_leaf(buf, area, 1, 28, "START");
    //draw_leaf(buf, area, 1, 35, "Project: Witty Gerbil - Sha Na Na          ");
    //draw_leaf(buf, area, 3, 0, &format!("BPM {:03}.{:03}",
        //state.bpm as u64,
        //((state.bpm % 1.0) * 1000.0) as u64
    //));
    //let position = state.transport.as_ref().map(|t|t.query());
    //if let Some(Ok(position)) = position {
        //let rate   = position.pos.frame_rate().unwrap();
        //let frame  = position.pos.frame();
        //let second = (frame as f64) / (rate as f64);
        //let minute = second / 60f64;
        //let bpm    = 120f64;
        //let div    = 4;
        //let beats  = minute * bpm;
        //let bars   = beats as u32 / div as u32;
        //let beat   = beats as u32 % div as u32 + 1;
        //let beat_sub = beats % 1.0;
        ////buf.set_string(
            ////area.x - 18, area.y + area.height,
            ////format!("BBT  {bars:04}:{beat:02}.{:02}", (beat_sub * 16.0) as u32),
            ////Style::default()
        ////);
        //draw_leaf(buf, area, 3, 13, &format!("BBT {bars:04}:{beat:02}.{:02}",
            //(beat_sub * 16.0) as u32
        //));
        //let time    = frame as f64 / rate as f64;
        //let seconds = time % 60.0;
        //let msec    = seconds % 1.0;
        //let minutes = (time / 60.0) % 60.0;
        //let hours   = time / 3600.0;
        //draw_leaf(buf, area, 3, 29, &format!("Time {:02}:{:02}:{:02}.{:03}",
            //hours as u64,
            //minutes as u64,
            //seconds as u64,
            //(msec * 1000.0) as u64
        //));
        //draw_leaf(buf, area, 3, 48, &format!("Rate {:>6}Hz", rate));
        //draw_leaf(buf, area, 3, 63, &format!("Frame {:>10}", frame));
    //}
    //let bbt = position.pos.bbt().map(|mut bbt|*bbt
        //.with_bpm(state.bpm)
        //.with_timesig(state.timesig.0, state.timesig.1));
        //.unwrap();
    //Line::from("Project:").render(area, buf);
    //if let Ok(position) = state.transport.query() {
        //let frame = position.pos.frame();
        //let rate  = position.pos.frame_rate();
        //let bbt   = position.pos.bbt().map(|mut bbt|*bbt
            //.with_bpm(state.bpm)
            //.with_timesig(state.timesig.0, state.timesig.1));
        //Line::from("Frame:").render(area.clone().offset(Offset { x: 0, y: 1 }), buf);
        //Line::from(format!("{frame}")).render(area.clone().offset(Offset { x: 0, y: 2 }), buf);
        //Line::from("Rate:").render(area.clone().offset(Offset { x: 10, y: 1 }), buf);
        //Line::from(match rate {
            //Some(rate) => format!("{rate}Hz"),
            //None       => String::from("(none)"),
        //}).render(area.clone().offset(Offset { x: 10, y: 2 }), buf);
        //Line::from("Time:").render(area.clone().offset(Offset { x: 20, y: 1 }), buf);
        //Line::from(match rate {
            //Some(rate) => format!("{:.03}", frame as f64 / rate as f64),
            //None       => String::from("(none)")
        //}).render(area.clone().offset(Offset { x: 20, y: 2 }), buf);
        //Line::from("BPM:").render(area.clone().offset(Offset { x: 30, y: 1 }), buf);
        //Line::from(match bbt {
            //Some(bbt)  => format!("{:.01}", bbt.bpm),
            //None       => String::from("(none)")
        //}).render(area.clone().offset(Offset { x: 30, y: 2 }), buf);
        //Line::from("TimeSig:").render(area.clone().offset(Offset { x: 40, y: 1 }), buf);
        //Line::from(match bbt {
            //Some(bbt)  => format!("{}/{}", bbt.sig_num, bbt.sig_denom),
            //None       => String::from("(none)")
        //}).render(area.clone().offset(Offset { x: 40, y: 2 }), buf);
        //Line::from("Beat:").render(area.clone().offset(Offset { x: 50, y: 1 }), buf);
        //Line::from(match bbt {
            //Some(bbt)  => format!("{}.{}.{}", bbt.bar, bbt.beat, bbt.tick),
            //None       => String::from("(none)")
        //}).render(area.clone().offset(Offset { x: 50, y: 2 }), buf);
    //}
    Ok(area)
}

//pub fn render (
    //state:  &mut Transport,
    //stdout: &mut Stdout,
    //mut offset: (u16, u16)
//) -> Result<(), Box<dyn Error>> {
    //let move_to = |col, row| MoveTo(offset.0 + col, offset.1 + row);
    //stdout.queue(move_to( 1, 0))?.queue(
        //Print("Project: ")
    //)?.queue(move_to(10, 0))?.queue(
        //PrintStyledContent(state.title.clone().white().bold())
    //)?;

    //if let Ok(position) = state.transport.query() {
        //let frame = position.pos.frame();
        //let rate  = position.pos.frame_rate();
        //let bbt   = position.pos.bbt().map(|mut bbt|*bbt
            //.with_bpm(state.bpm)
            //.with_timesig(state.timesig.0, state.timesig.1));
        //stdout
            //.queue(move_to( 1, 1))?.queue(Print("Frame: "))?
            //.queue(move_to( 1, 2))?.queue(
                //PrintStyledContent(
                    //format!("{frame}").white().bold(),
                //))?
            //.queue(move_to(11, 1))?.queue(Print("Rate: "))?
            //.queue(move_to(11, 2))?.queue(
                //PrintStyledContent(match rate {
                    //Some(rate) => format!("{rate}Hz"),
                    //None       => String::from("(none)"),
                //}.white().bold())
            //)?
            //.queue(move_to(20, 1))?.queue(Print("Time: "))?
            //.queue(move_to(20, 2))?.queue(
                //PrintStyledContent(match rate {
                    //Some(rate) => format!("{:.03}", frame as f64 / rate as f64),
                    //None       => String::from("(none)")
                //}.white().bold())
            //)?
            //.queue(move_to(30, 1))?.queue(Print("BPM: "))?
            //.queue(move_to(30, 2))?.queue(
                //PrintStyledContent(match bbt {
                    //Some(bbt)  => format!("{:.01}", bbt.bpm),
                    //None       => String::from("(none)")
                //}.white().bold())
            //)?
            //.queue(move_to(39, 1))?.queue(Print("Timesig: "))?
            //.queue(move_to(39, 2))?.queue(
                //PrintStyledContent(match bbt {
                    //Some(bbt)  => format!("{}/{}", bbt.sig_num, bbt.sig_denom),
                    //None       => String::from("(none)")
                //}.white().bold())
            //)?
            //.queue(move_to(50, 1))?.queue(Print("Beat: "))?
            //.queue(move_to(50, 2))?.queue(
                //PrintStyledContent(match bbt {
                    //Some(bbt)  => format!("{}.{}.{}", bbt.bar, bbt.beat, bbt.tick),
                    //None       => String::from("(none)")
                //}.white().bold())
            //)?;
    //}
    //Ok(())
//}

pub fn handle (state: &mut Transport, event: &AppEvent) -> Result<(), Box<dyn Error>> {
    Ok(())
}

pub const ACTIONS: [(&'static str, &'static str);4] = [
    ("?",             "Toggle help"),
    ("(Shift-)Tab",   "Switch pane"),
    ("Arrows",        "Navigate"),
    ("(Shift-)Space", "⯈ Play/pause"),
];

struct TransportJack;

impl NotificationHandler for TransportJack {
    fn thread_init (&self, _: &Client) {
    }

    fn shutdown (&mut self, status: ClientStatus, reason: &str) {
    }

    fn freewheel (&mut self, _: &Client, is_enabled: bool) {
    }

    fn sample_rate (&mut self, _: &Client, _: Frames) -> Control {
        Control::Quit
    }

    fn client_registration (&mut self, _: &Client, name: &str, is_reg: bool) {
    }

    fn port_registration (&mut self, _: &Client, port_id: PortId, is_reg: bool) {
    }

    fn port_rename (&mut self, _: &Client, id: PortId, old: &str, new: &str) -> Control {
        Control::Continue
    }

    fn ports_connected (&mut self, _: &Client, id_a: PortId, id_b: PortId, are: bool) {
    }

    fn graph_reorder (&mut self, _: &Client) -> Control {
        Control::Continue
    }

    fn xrun (&mut self, _: &Client) -> Control {
        Control::Continue
    }
}
