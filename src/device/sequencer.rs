use crate::prelude::*;
use ratatui::style::Stylize;

type Sequence = std::collections::BTreeMap<u32, Vec<::midly::MidiMessage>>;

pub struct Sequencer {
    name:            String,
    transport:       ::jack::Transport,
    /// Samples per second
    rate:            Hz,
    /// Beats per minute
    tempo:           Tempo,
    /// MIDI resolution (a.k.a. PPQ)
    ticks_per_beat: u64,
    /// Sequencer resolution, e.g. 16 steps per beat.
    steps_per_beat:  u64,
    /// Steps in sequence, e.g. 64 16ths = 4 beat loop.
    steps:           u64,
    input_port:      Port<MidiIn>,
    input_connect:   Vec<String>,
    /// Play input through output.
    monitoring:      bool,
    /// Red keys on piano roll.
    notes_on:        Vec<bool>,
    /// Write input to sequence.
    recording:       bool,
    /// Map: tick -> MIDI events at tick
    sequence:        Sequence,
    /// Don't delete when recording.
    overdub:         bool,
    /// Play sequence to output.
    playing:         bool,
    output_port:     Port<MidiOut>,
    output_connect:  Vec<String>,

    /// Display mode
    mode:            SequencerView,
    /// Range of notes to display
    note_axis:       (u16, u16),
    /// Position of cursor within note range
    note_cursor:     u16,
    /// Range of time steps to display
    time_axis:       (u16, u16),
    /// Position of cursor within time range
    time_cursor:     u16,
}

#[derive(Debug, Clone)]
enum SequencerView {
    Tiny,
    Compact,
    Horizontal,
    Vertical,
}

impl Sequencer {
    pub fn new (name: &str) -> Usually<DynamicDevice<Self>> {
        let (client, _status) = Client::new(name, ClientOptions::NO_START_SERVER)?;
        DynamicDevice::new(render, handle, process, Self {
            name:            name.into(),
            mode:            SequencerView::Vertical,
            note_axis:       (36, 68),
            note_cursor:     0,
            time_axis:       (0,  64),
            time_cursor:     0,
            rate:            Hz(client.sample_rate() as u32),
            tempo:           Tempo(120000),
            ticks_per_beat:  96,
            steps_per_beat:  8,
            steps:           64,
            transport:       client.transport(),
            input_port:      client.register_port("in", MidiIn::default())?,
            input_connect:   vec!["nanoKEY Studio * (capture): *".into()],
            monitoring:      true,
            notes_on:        vec![false;128],
            playing:         true,
            recording:       true,
            sequence:        std::collections::BTreeMap::new(),
            overdub:         true,
            output_port:     client.register_port("out", MidiOut::default())?,
            output_connect:  vec![],
        }).activate(client)
    }

    /// Beats per second
    #[inline] fn bps (&self) -> f64 {
        self.tempo.0 as f64 / 60000.0
    }

    /// Frames per second
    #[inline] fn fps (&self) -> u64 {
        self.rate.0 as u64
    }
    /// Frames per beat
    #[inline] fn fpb (&self) -> f64 {
        self.fps() as f64 / self.bps()
    }
    /// Frames per tick FIXME double times
    #[inline] fn fpt (&self) -> f64 {
        self.fps() as f64 / self.tps()
    }
    /// Frames per loop
    #[inline] fn fpl (&self) -> f64 {
        self.fpb() * self.steps as f64 / self.steps_per_beat as f64
    }

    /// Ticks per beat
    #[inline] fn tpb (&self) -> f64 {
        self.ticks_per_beat as f64
    }
    /// Ticks per second
    #[inline] fn tps (&self) -> f64 {
        self.bps() * self.tpb()
    }

    fn frames_to_ticks (&self, start: u64, end: u64) -> Vec<(u64, u64)> {
        let fpl             = self.fpl() as u64;
        let start_frame     = start % fpl;
        let end_frame       = end   % fpl;
        let fpt             = self.fpt();
        let mut ticks       = vec![];
        let mut add_frame   = |frame: f64|{
            let jitter      = frame.rem_euclid(fpt);
            let last_jitter = (frame - 1.0).max(0.0) % fpt;
            let next_jitter = frame + 1.0 % fpt;
            if jitter <= last_jitter && jitter <= next_jitter {
                ticks.push((frame as u64 % (end-start), (frame / fpt) as u64));
            };
        };
        if start_frame < end_frame {
            for frame in start_frame..end_frame {
                add_frame(frame as f64);
            }
        } else {
            let mut frame = start_frame;
            loop {
                add_frame(frame as f64);
                frame = frame + 1;
                if frame >= fpl {
                    frame = 0;
                    loop {
                        add_frame(frame as f64);
                        frame = frame + 1;
                        if frame >= end_frame.saturating_sub(1) {
                            break
                        }
                    }
                    break
                }
            }
        }
        ticks
    }
}

pub fn process (s: &mut Sequencer, _: &Client, scope: &ProcessScope) -> Control {
    process_out(s, scope);
    process_in(s, scope);
    Control::Continue
}

fn process_in (s: &mut Sequencer, scope: &ProcessScope) {
    if !s.recording {
        return
    }
    let pos   = s.transport.query().unwrap().pos;
    let usecs = Frame(pos.frame()).to_usec(&s.rate).0;
    let steps = usecs / s.tempo.usec_per_step(s.steps_per_beat as u64).0;
    let step  = steps % s.steps;
    let tick  = step * s.ticks_per_beat / s.steps_per_beat;

    for event in s.input_port.iter(scope) {
        match midly::live::LiveEvent::parse(event.bytes).unwrap() {
            midly::live::LiveEvent::Midi { channel: _, message } => match message {
                midly::MidiMessage::NoteOn { key, vel: _ } => {
                    s.notes_on[key.as_int() as usize] = true;
                    if s.sequence.contains_key(&(tick as u32)) {
                        s.sequence.get_mut(&(tick as u32)).unwrap().push(message.clone());
                    } else {
                        s.sequence.insert(tick as u32, vec![message.clone()]);
                    }
                },
                midly::MidiMessage::NoteOff { key, vel: _ } => {
                    s.notes_on[key.as_int() as usize] = false;
                    if s.sequence.contains_key(&(tick as u32)) {
                        s.sequence.get_mut(&(tick as u32)).unwrap().push(message.clone());
                    } else {
                        s.sequence.insert(tick as u32, vec![message.clone()]);
                    }
                },
                _ => {}
            },
            _ => {}
        }
    }
}

fn process_out (s: &mut Sequencer, scope: &ProcessScope) {
    if !s.playing {
        return
    }
    let transport = s.transport.query().unwrap();
    if transport.state != ::jack::TransportState::Rolling {
        return
    }
    let frame = transport.pos.frame() as u64;
    let ticks = s.frames_to_ticks(frame, frame + scope.n_frames() as u64);
    let mut writer = s.output_port.writer(scope);
    for (time, tick) in ticks.iter() {
        if let Some(events) = s.sequence.get(&(*tick as u32)) {
            for message in events.iter() {
                let mut buf = vec![];
                ::midly::live::LiveEvent::Midi {
                    channel: 1.into(),
                    message: *message,
                }.write(&mut buf).unwrap();
                let midi = ::jack::RawMidi {
                    time: *time as u32,
                    bytes: &buf
                };
                writer.write(&midi).expect(&format!("{midi:?}"))
            }
        }
    }
}

fn render (s: &Sequencer, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
    let Rect { x, y, width, .. } = area;
    let (time0, time1) = s.time_axis;
    let (note0, note1) = s.note_axis;
    let pos   = s.transport.query().unwrap().pos;
    let frame = pos.frame();
    let rate  = pos.frame_rate().unwrap();
    let usecs = Frame(frame).to_usec(&Hz(rate)).0;
    let usec_per_step = s.tempo.usec_per_step(s.steps_per_beat as u64).0;
    let steps = usecs / usec_per_step;
    let header = draw_header(s, buf, area, steps)?;
    let piano = match s.mode {
        SequencerView::Tiny =>
            Rect { x, y, width, height: 0 },
        SequencerView::Compact =>
            Rect { x, y, width, height: 0 },
        SequencerView::Vertical => draw_vertical(s, buf, Rect {
            x,
            y: y + header.height,
            width:  3 + note1 - note0,
            height: 3 + time1 - time0,
        }, steps)?,
        SequencerView::Horizontal => draw_horizontal(s, buf, Rect {
            x,
            y: y + header.height,
            width:  3 + time1 - time0,
            height: 3 + note1 - note0,
        })?,
    };
    Ok(draw_box(buf, Rect {
        x,
        y,
        width:  header.width.max(piano.width),
        height: header.height + piano.height + 3
    }))
}

fn draw_header (s: &Sequencer, buf: &mut Buffer, area: Rect, beat: u64) -> Usually<Rect> {
    let rep   = beat / s.steps;
    let step  = beat % s.steps;
    let reps  = s.steps / s.steps_per_beat;
    let steps = s.steps % s.steps_per_beat;
    let Rect { x, y, .. } = area;
    let style = Style::default().gray();
    buf.set_string(x + 1, y + 1, &format!("            │ {rep}.{step:2} / {reps}.{steps}"), style);
    buf.set_string(x + 2, y + 1, &format!("{}", &s.name), style.white().bold());
    buf.set_string(x + 1, y + 2, &format!(" ▶ PLAY     │ ⏹ STOP │       │"), style);
    buf.set_string(x + 2, y + 2, &format!("▶ PLAY"), if s.playing {
        Style::default().green()
    } else {
        Style::default().dim()
    });
    buf.set_string(x + 24, y + 2, &format!("⏺ REC"), if s.recording {
        Style::default().red()
    } else {
        Style::default().dim()
    });
    buf.set_string(x + 32, y + 2, &format!("⏺ DUB"), if s.overdub {
        Style::default().yellow()
    } else {
        Style::default().dim()
    });
    Ok(Rect { x, y, width: 39, height: 4 })
}

const KEY_WHITE: Style = Style {
    fg: Some(Color::Gray),
    bg: None,
    underline_color: None,
    add_modifier: ::ratatui::style::Modifier::empty(),
    sub_modifier: ::ratatui::style::Modifier::empty(),
};

const KEY_BLACK: Style = Style {
    fg: Some(Color::Black),
    bg: None,
    underline_color: None,
    add_modifier: ::ratatui::style::Modifier::empty(),
    sub_modifier: ::ratatui::style::Modifier::empty(),
};

const KEY_HORIZONTAL_STYLE: [Style;12] = [
    KEY_WHITE, KEY_BLACK, KEY_WHITE, KEY_BLACK, KEY_WHITE,
    KEY_WHITE, KEY_BLACK, KEY_WHITE, KEY_BLACK, KEY_WHITE, KEY_BLACK, KEY_WHITE,
];

fn draw_vertical (s: &Sequencer, buf: &mut Buffer, area: Rect, beat: u64) -> Usually<Rect> {
    let Rect { x, y, .. } = area;
    let (time0, time1) = s.time_axis;
    let (note0, note1) = s.note_axis;
    let bw = Style::default().dim();
    let bg = Style::default().on_black();
    for key in note0..note1 {
        let x = x + 5 + key - note0;
        if key % 12 == 0 {
            let octave = format!("C{}", (key / 12) as i8 - 4);
            buf.set_string(x, y, &octave, Style::default());
        }
        let mut color = KEY_HORIZONTAL_STYLE[key as usize % 12];
        let mut is_on = s.notes_on[key as usize];
        let step = beat % s.steps;
        let (a, b, c) = (
            (step + 0) as u32 * s.ticks_per_beat as u32 / s.steps_per_beat as u32,
            (step + 1) as u32 * s.ticks_per_beat as u32 / s.steps_per_beat as u32,
            (step + 2) as u32 * s.ticks_per_beat as u32 / s.steps_per_beat as u32,
        );
        let key = ::midly::num::u7::from(key as u8);
        is_on = is_on || contains_note_on(&s.sequence, key, a, b);
        is_on = is_on || contains_note_on(&s.sequence, key, b, c);
        if is_on {
            color = Style::default().red();
        }
        buf.set_string(x, y - 1, &format!("▄"), color);
    }
    for step in time0..time1 {
        let y = y - time0 + step / 2;
        let step = step as u64;
        //buf.set_string(x + 5, y, &" ".repeat(32.max(note1-note0)as usize), bg);
        if step % s.steps_per_beat == 0 {
            buf.set_string(x + 2, y, &format!("{:2} ", step + 1), Style::default());
        }
        for k in note0..note1 {
            let key = ::midly::num::u7::from_int_lossy(k as u8);
            if step % 2 == 0 {
                let (a, b, c) = (
                    (step + 0) as u32 * s.ticks_per_beat as u32 / s.steps_per_beat as u32,
                    (step + 1) as u32 * s.ticks_per_beat as u32 / s.steps_per_beat as u32,
                    (step + 2) as u32 * s.ticks_per_beat as u32 / s.steps_per_beat as u32,
                );
                let (character, style) = match (
                    contains_note_on(&s.sequence, key, a, b),
                    contains_note_on(&s.sequence, key, b, c),
                ) {
                    (true, true)   => ("█", bg),
                    (true, false)  => ("▀", bg),
                    (false, true)  => ("▄", bg),
                    (false, false) => (" ", bg),
                };
                buf.set_string(x + 5 + k - note0, y, character, style);
            }
        }
        if beat % s.steps == step as u64 {
            buf.set_string(x + 4, y, if beat % 2 == 0 { "▀" } else { "▄" }, Style::default().yellow());
            for key in note0..note1 {
                let color = if s.notes_on[key as usize] {
                    Style::default().red()
                } else {
                    KEY_HORIZONTAL_STYLE[key as usize % 12]
                };
            }
        }
    }
    let height = (time1-time0)/2;
    buf.set_string(x + 2, y + height + 1, format!(
        "Q 1/{} | N {} ({}-{}) | T {} ({}-{})",
        4 * s.steps_per_beat,
        s.note_axis.0 + s.note_cursor,
        s.note_axis.0,
        s.note_axis.1 - 1,
        s.time_axis.0 + s.time_cursor + 1,
        s.time_axis.0 + 1,
        s.time_axis.1,
    ), Style::default().dim());
    buf.set_string(
        x + 5 + s.note_cursor,
        y + s.time_cursor / 2,
        if s.time_cursor % 2 == 0 { "▀" } else { "▄" },
        Style::default()
    );
    Ok(Rect { x, y, width: area.width, height })
}

fn contains_note_on (sequence: &Sequence, k: ::midly::num::u7, start: u32, end: u32) -> bool {
    for (i, (t, events)) in sequence.range(start..end).enumerate() {
        for event in events.iter() {
            match event {
                ::midly::MidiMessage::NoteOn {key,..} => {
                    if *key == k {
                        return true
                    }
                }
                _ => {}
            }
        }
    }
    return false
}

const KEYS_VERTICAL: [&'static str; 6] = [
    "▀", "▀", "▀", "█", "▄", "▄",
];

fn draw_horizontal (s: &Sequencer, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
    let Rect { x, y, .. } = area;
    let (time0, time1) = s.time_axis;
    let (note0, note1) = s.note_axis;
    let bw = Style::default().dim();
    let bg = Style::default().on_black();
    for i in 0..32.max(note1-note0)/2 {
        let y = y + i;
        buf.set_string(x + 1, y, KEYS_VERTICAL[(i % 6) as usize], bw);
        buf.set_string(x + 2, y, "█", bw);
        buf.set_string(x + 5, y, &" ".repeat((time1 - time0) as usize), bg);
        if i % 6 == 0 {
            let octave = format!("C{}", ((note1 - i) / 6) as i8 - 4);
            buf.set_string(x+5, y, &octave, Style::default());
        }
    }
    for step in time0..time1 {
        let time_start = step as u32 * s.ticks_per_beat as u32;
        let time_end   = (step + 1) as u32 * s.ticks_per_beat as u32;
        for (i, (t, events)) in s.sequence.range(time_start..time_end).enumerate() {
            if events.len() > 0 {
                buf.set_string(x + 5 + step as u16, y, "█", bw);
            }
        }
    }
    let height = 32.max(note1 - note0) / 2;
    buf.set_string(x + 2, y + height + 1, format!(
        "   Q 1/{} | N {} ({}-{}) | T {} ({}-{})",
        4 * s.steps_per_beat,
        s.note_axis.0 + s.note_cursor,
        s.note_axis.0,
        s.note_axis.1 - 1,
        s.time_axis.0 + s.time_cursor + 1,
        s.time_axis.0 + 1,
        s.time_axis.1,
    ), Style::default().dim());
    buf.set_string(
        x + 5 + s.time_cursor,
        y + s.note_cursor / 2,
        if s.note_cursor % 2 == 0 { "▀" } else { "▄" },
        Style::default()
    );
    Ok(Rect { x, y, width: time1 - time0 + 6, height})
}

pub fn handle (s: &mut Sequencer, event: &AppEvent) -> Result<(), Box<dyn Error>> {
    handle_keymap(COMMANDS, s, event)
}

pub const COMMANDS: &'static [KeyBinding<Sequencer>] = keymap!(Sequencer {
    [Up,        NONE,  "cursor_up",     "move cursor up",           cursor_up],
    [Down,      NONE,  "cursor_down",   "move cursor down",         cursor_down],
    [Left,      NONE,  "cursor_left",   "move cursor left",         cursor_left],
    [Right,     NONE,  "cursor_right",  "move cursor right",        cursor_right],
    [Char(']'), NONE,  "cursor_inc",    "increase note duration",   cursor_duration_inc],
    [Char('['), NONE,  "cursor_dec",    "decrease note duration",   cursor_duration_dec],
    [Char('`'), NONE,  "mode_next",     "Next view mode",           mode_next],
    [Char('+'), NONE,  "zoom_in",       "Zoom in",                  nop],
    [Char('-'), NONE,  "zoom_out",      "Zoom out",                 nop],
    [Char('a'), NONE,  "note_add",      "Add note",                 note_add],
    [Char('d'), NONE,  "note_del",      "Delete note",              note_del],
    [CapsLock,  NONE,  "advance",       "Toggle auto advance",      nop],
    [Char('w'), NONE,  "rest",          "Advance by note duration", nop],
    [Char('r'), NONE,  "record",        "Toggle recodring",         toggle_record],
    [Char('o'), NONE,  "overdub",       "Toggle overdub",           toggle_overdub],
    [Char('p'), NONE,  "play",          "Toggle play/pause",        toggle_play],
    [Char('s'), NONE,  "stop",          "Stop and rewind",          stop_and_rewind],
    [Char('q'), NONE,  "quantize_next", "Next quantize value",      quantize_next],
    [Char('Q'), SHIFT, "quantize_prev", "Previous quantize value",  quantize_prev],
    [Char('n'), NONE,  "note_axis",     "Focus note axis",          nop],
    [Char('t'), NONE,  "time_axis",     "Focus time axis",          nop],
    [Char('v'), NONE,  "variations",    "Focus variation selector", nop],
    [Char('s'), SHIFT, "sync",          "Focus sync selector",      nop]
});

fn nop (_: &mut Sequencer) {
}
fn note_add (s: &mut Sequencer) {
    let pos   = s.transport.query().unwrap().pos;
    let usecs = Frame(pos.frame()).to_usec(&s.rate).0;
    let steps = usecs / s.tempo.usec_per_step(s.steps_per_beat as u64).0;
    let step  = (s.time_axis.0 + s.time_cursor) as u32;
    let start = (step as u64 * s.ticks_per_beat / s.steps_per_beat) as u32;
    let end   = ((step + 1) as u64 * s.ticks_per_beat / s.steps_per_beat) as u32;
    let key      = ::midly::num::u7::from_int_lossy((s.note_cursor + s.note_axis.0) as u8);
    let note_on  = ::midly::MidiMessage::NoteOn { key, vel: 100.into() };
    let note_off = ::midly::MidiMessage::NoteOff { key, vel: 100.into() };
    if s.sequence.contains_key(&start) {
        s.sequence.get_mut(&start).unwrap().push(note_on.clone());
    } else {
        s.sequence.insert(start, vec![note_on]);
    }
    if s.sequence.contains_key(&end) {
        s.sequence.get_mut(&end).unwrap().push(note_off.clone());
    } else {
        s.sequence.insert(end, vec![note_off]);
    }
}
fn note_del (_: &mut Sequencer) {
}
fn time_cursor_inc (s: &mut Sequencer) {
    let time = s.time_axis.1 - s.time_axis.0;
    s.time_cursor = ((time + s.time_cursor) + 1) % time
}
fn time_cursor_dec (s: &mut Sequencer) {
    let time = s.time_axis.1 - s.time_axis.0;
    s.time_cursor = ((time + s.time_cursor) - 1) % time
}
fn note_cursor_inc (s: &mut Sequencer) {
    let note = s.note_axis.1 - s.note_axis.0;
    s.note_cursor = ((note + s.note_cursor) + 1) % note
}
fn note_cursor_dec (s: &mut Sequencer) {
    let note = s.note_axis.1 - s.note_axis.0;
    s.note_cursor = ((note + s.note_cursor) - 1) % note
}
fn cursor_up (s: &mut Sequencer) {
    match s.mode {
        SequencerView::Vertical   => time_cursor_dec(s),
        SequencerView::Horizontal => note_cursor_dec(s),
        _ => unimplemented!()
    }
}
fn cursor_down (s: &mut Sequencer) {
    match s.mode {
        SequencerView::Vertical   => time_cursor_inc(s),
        SequencerView::Horizontal => note_cursor_inc(s),
        _ => unimplemented!()
    }
}
fn cursor_left (s: &mut Sequencer) {
    let time = s.time_axis.1 - s.time_axis.0;
    let note = s.note_axis.1 - s.note_axis.0;
    match s.mode {
        SequencerView::Vertical   => note_cursor_dec(s),
        SequencerView::Horizontal => time_cursor_dec(s),
        _ => unimplemented!()
    }
}
fn cursor_right (s: &mut Sequencer) {
    let time = s.time_axis.1 - s.time_axis.0;
    let note = s.note_axis.1 - s.note_axis.0;
    match s.mode {
        SequencerView::Vertical   => note_cursor_inc(s),
        SequencerView::Horizontal => time_cursor_inc(s),
        _ => unimplemented!()
    }
}
fn cursor_duration_inc (s: &mut Sequencer) {
    //s.cursor.2 = s.cursor.2 + 1
}
fn cursor_duration_dec (s: &mut Sequencer) {
    //if s.cursor.2 > 0 { s.cursor.2 = s.cursor.2 - 1 }
}
fn mode_next (s: &mut Sequencer) {
    s.mode = s.mode.next()
}
impl SequencerView {
    fn next (&self) -> Self {
        match self {
            Self::Horizontal => Self::Vertical,
            Self::Vertical   => Self::Horizontal,
            _ => self.clone()
        }
    }
}
fn stop_and_rewind (s: &mut Sequencer) {
    s.playing = false
}
fn toggle_play (s: &mut Sequencer) {
    s.playing = !s.playing
}
fn toggle_record (s: &mut Sequencer) {
    s.recording = !s.recording
}
fn toggle_overdub (s: &mut Sequencer) {
    s.overdub = !s.overdub
}
fn quantize_next (s: &mut Sequencer) {
    if s.steps_per_beat < 64 {
        s.steps_per_beat = s.steps_per_beat * 2
    }
}
fn quantize_prev (s: &mut Sequencer) {
    if s.steps_per_beat > 1 {
        s.steps_per_beat = s.steps_per_beat / 2
    }
}

#[cfg(test)] mod test {
    use super::*;

    #[test]
    fn test_sequencer_output () -> Usually<()> {
        let sequencer = Sequencer::new("test")?;
        let mut s = sequencer.state.lock().unwrap();
        s.rate  = Hz(48000);
        s.tempo = Tempo(240_000);
        println!("F/S = {:.03}", s.fps());
        println!("B/S = {:.03}", s.bps());
        println!("F/B = {:.03}", s.fpb());
        println!("T/B = {:.03}", s.tpb());
        println!("F/T = {:.03}", s.fpt());
        println!("F/L = {:.03}", s.fpl());
        println!("T/L = {:.03}", s.tpl());
        let fpt = s.fpt();
        let frames_per_chunk = 240;
        let chunk = |chunk: u64| s.frames_to_ticks(
            chunk * frames_per_chunk,
            (chunk + 1) * frames_per_chunk
        );
        //for i in 0..2000 {
            //println!("{i} {:?}", chunk(i));
        //}
        assert_eq!(chunk(0), vec![(0, 0), (125, 1)]);
        assert_eq!(chunk(1), vec![(10, 2), (135, 3)]);
        assert_eq!(chunk(12), vec![(120, 24)]);
        assert_eq!(chunk(412), vec![(120, 24)]);
        assert_eq!(chunk(413), vec![(5, 25), (130, 26)]);
        Ok(())
    }
}
