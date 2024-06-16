use crate::prelude::*;
use ratatui::style::Stylize;

type Sequence = std::collections::BTreeMap<u32, Vec<::midly::MidiMessage>>;

pub struct Sequencer {
    name:           String,
    mode:           SequencerView,
    note_axis:      (u16, u16),
    note_cursor:    u16,
    time_axis:      (u16, u16),
    time_cursor:    u16,
    rate:           Hz,
    tempo:          Tempo,
    steps:          u64,
    divisions:      u64,
    transport:      ::jack::Transport,
    sequence:       Sequence,
    ppq:            u64,
    input_port:     Port<MidiIn>,
    input_connect:  Vec<String>,
    output_port:    Port<MidiOut>,
    output_connect: Vec<String>,
    playing:        bool,
    recording:      bool,
    overdub:        bool,
    notes_on:       Vec<bool>,
}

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
            name:           name.into(),
            mode:           SequencerView::Vertical,
            note_axis:      (36, 60),
            note_cursor:    0,
            time_axis:      (0,  64),
            time_cursor:    0,
            rate:           Hz(client.sample_rate() as u32),
            tempo:          Tempo(120000),
            transport:      client.transport(),
            input_port:     client.register_port("in", MidiIn::default())?,
            input_connect:  vec!["nanoKEY Studio * (capture): *".into()],
            output_port:    client.register_port("out", MidiOut::default())?,
            output_connect: vec![],
            ppq:            96,
            sequence:       std::collections::BTreeMap::new(),
            playing:        true,
            recording:      true,
            overdub:        true,
            notes_on:       vec![false;128],
            steps:          64,
            divisions:      16,
        }).activate(client)
    }
}

pub fn process (state: &mut Sequencer, client: &Client, scope: &ProcessScope) -> Control {
    process_out(state, scope);
    process_in(state, scope);
    Control::Continue
}

fn process_in (state: &mut Sequencer, scope: &ProcessScope) {
    let pos   = state.transport.query().unwrap().pos;
    let usecs = Frame(pos.frame()).to_usec(&state.rate).0;
    let steps = usecs / state.tempo.usec_per_step(state.divisions as u64).0;
    let step  = steps % state.steps;
    let tick  = step * state.ppq / state.divisions;

    for event in state.input_port.iter(scope) {
        match midly::live::LiveEvent::parse(event.bytes).unwrap() {
            midly::live::LiveEvent::Midi { channel, message } => match message {
                midly::MidiMessage::NoteOn { key, vel } => {
                    state.notes_on[key.as_int() as usize] = true;
                    if state.sequence.contains_key(&(tick as u32)) {
                        state.sequence.get_mut(&(tick as u32)).unwrap().push(message.clone());
                    } else {
                        state.sequence.insert(tick as u32, vec![message.clone()]);
                    }
                },
                midly::MidiMessage::NoteOff { key, vel } => {
                    state.notes_on[key.as_int() as usize] = false;
                    if state.sequence.contains_key(&(tick as u32)) {
                        state.sequence.get_mut(&(tick as u32)).unwrap().push(message.clone());
                    } else {
                        state.sequence.insert(tick as u32, vec![message.clone()]);
                    }
                },
                _ => {}
            },
            _ => {}
        }
    }
}

fn process_out (state: &mut Sequencer, scope: &ProcessScope) {
    if state.playing {
        let size  = scope.n_frames();
        let start = scope.last_frame_time();
        let end   = start + size;
        let mut writer = state.output_port.writer(scope);
        let pulse_usec = state.tempo.usec_per_step(state.ppq as u64).0;
        let tick_start = Frame(start).to_usec(&state.rate).0 / pulse_usec;
        let tick_end   = Frame(end).to_usec(&state.rate).0   / pulse_usec;
        for (i, (t, events)) in state.sequence.range(tick_start as u32..tick_end as u32).enumerate() {
            if events.len() > 0 {
                panic!("{events:?}");
            }
        }
        //for time in start..end {
            //let usecs = Frame(time).to_usec(&state.rate).0;
            //let ticks = usecs / state.tempo.usec_per_step(state.ppq as u64).0;
            ////println!("{usecs} = {ticks}");
        //}
    }
}

impl NotificationHandler for Sequencer {
    fn thread_init (&self, _: &Client) {}
    fn shutdown (&mut self, status: ClientStatus, reason: &str) {}
    fn freewheel (&mut self, _: &Client, is_enabled: bool) {}
    fn sample_rate (&mut self, _: &Client, _: Frames) -> Control {
        Control::Quit
    }
    fn client_registration (&mut self, _: &Client, name: &str, is_reg: bool) {}
    fn port_registration (&mut self, _: &Client, port_id: PortId, is_reg: bool) {}
    fn port_rename (&mut self, _: &Client, id: PortId, old: &str, new: &str) -> Control {
        Control::Continue
    }
    fn ports_connected (&mut self, _: &Client, id_a: PortId, id_b: PortId, are: bool) {}
    fn graph_reorder (&mut self, _: &Client) -> Control {
        Control::Continue
    }
    fn xrun (&mut self, _: &Client) -> Control {
        Control::Continue
    }
}

fn render (state: &Sequencer, buf: &mut Buffer, mut area: Rect)
    -> Usually<Rect>
{
    let Rect { x, y, width, height } = area;
    let (time0, time1) = state.time_axis;
    let (note0, note1) = state.note_axis;
    let pos   = state.transport.query().unwrap().pos;
    let frame = pos.frame();
    let rate  = pos.frame_rate().unwrap();
    let usecs = Frame(frame).to_usec(&Hz(rate)).0;
    let usec_per_beat = state.tempo.usec_per_beat().0;
    let usec_per_tick = state.tempo.usec_per_step(state.ppq).0;
    let usec_per_step = state.tempo.usec_per_step(state.divisions as u64).0;
    let steps = usecs / usec_per_step;
    let header = draw_state_header(state, buf, area, steps)?;
    let piano = match state.mode {
        SequencerView::Tiny =>
            Rect { x, y, width, height: 0 },
        SequencerView::Compact =>
            Rect { x, y, width, height: 0 },
        SequencerView::Vertical => draw_state_vertical(state, buf, Rect {
            x,
            y: y + header.height,
            width:  3 + note1 - note0,
            height: 3 + time1 - time0,
        }, steps)?,
        SequencerView::Horizontal => draw_state_horizontal(state, buf, Rect {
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
        height: header.height + piano.height + 1
    }))
}

fn draw_state_header (state: &Sequencer, buf: &mut Buffer, area: Rect, beat: u64) -> Usually<Rect> {
    let rep   = beat / state.steps;
    let step  = beat % state.steps;
    let reps  = state.steps / state.divisions;
    let steps = state.steps % state.divisions;
    let Rect { x, y, width, height } = area;
    let style = Style::default().gray();
    buf.set_string(x + 1, y + 1, &format!("            │ {rep}.{step:2} / {reps}.{steps}"), style);
    buf.set_string(x + 2, y + 1, &format!("{}", &state.name), style.white().bold());
    buf.set_string(x + 1, y + 2, &format!(" ▶ PLAY     │ ⏹ STOP │       │"), style);
    buf.set_string(x + 2, y + 2, &format!("▶ PLAY"), if state.playing {
        Style::default().green()
    } else {
        Style::default().dim()
    });
    buf.set_string(x + 24, y + 2, &format!("⏺ REC"), if state.recording {
        Style::default().red()
    } else {
        Style::default().dim()
    });
    buf.set_string(x + 32, y + 2, &format!("⏺ DUB"), if state.overdub {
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

fn draw_state_vertical (state: &Sequencer, buf: &mut Buffer, area: Rect, beat: u64) -> Usually<Rect> {
    let Rect { x, y, .. } = area;
    let transport = state.transport.query().unwrap();
    let (time0, time1) = state.time_axis;
    let (note0, note1) = state.note_axis;
    let bw = Style::default().dim();
    let bg = Style::default().on_black();
    for key in note0..note1.max(note0+32) {
        let x = x + 5 + key - note0;
        if key % 12 == 0 {
            let octave = format!("C{}", (key / 12) as i8 - 4);
            buf.set_string(x, y, &octave, Style::default());
        }
        let mut color = KEY_HORIZONTAL_STYLE[key as usize % 12];
        let mut is_on = state.notes_on[key as usize];
        let step = beat % state.steps;
        let (a, b, c) = (
            (step + 0) as u32 * state.ppq as u32 / state.divisions as u32,
            (step + 1) as u32 * state.ppq as u32 / state.divisions as u32,
            (step + 2) as u32 * state.ppq as u32 / state.divisions as u32,
        );
        let key = ::midly::num::u7::from(key as u8);
        is_on = is_on || contains_note_on(&state.sequence, key, a, b);
        is_on = is_on || contains_note_on(&state.sequence, key, b, c);
        if is_on {
            color = Style::default().red();
        }
        buf.set_string(x, y - 1, &format!("▄"), color);
    }
    for step in time0..time1 {
        let y = y - time0 + step / 2;
        let step = step as u64;
        //buf.set_string(x + 5, y, &" ".repeat(32.max(note1-note0)as usize), bg);
        if step % state.divisions == 0 {
            buf.set_string(x + 2, y, &format!("{:2} ", step + 1), Style::default());
        }
        for k in note0..note1.max(note0+32) {
            let key = ::midly::num::u7::from_int_lossy(k as u8);
            if step % 2 == 0 {
                let (a, b, c) = (
                    (step + 0) as u32 * state.ppq as u32 / state.divisions as u32,
                    (step + 1) as u32 * state.ppq as u32 / state.divisions as u32,
                    (step + 2) as u32 * state.ppq as u32 / state.divisions as u32,
                );
                let (character, style) = match (
                    contains_note_on(&state.sequence, key, a, b),
                    contains_note_on(&state.sequence, key, b, c),
                ) {
                    (true, true)   => ("█", bg),
                    (true, false)  => ("▀", bg),
                    (false, true)  => ("▄", bg),
                    (false, false) => (" ", bg),
                };
                buf.set_string(x + 5 + k - note0, y, character, style);
            }
        }
        if beat % state.steps == step as u64 {
            buf.set_string(x + 1, y, if beat % 2 == 0 { "▀" } else { "▄" }, Style::default().yellow());
            for key in note0..note1.max(note0+32) {
                let color = if state.notes_on[key as usize] {
                    Style::default().red()
                } else {
                    KEY_HORIZONTAL_STYLE[key as usize % 12]
                };
            }
        }
    }
    buf.set_string(
        x + 5 + state.note_cursor,
        y + state.time_cursor / 2,
        if state.time_cursor % 2 == 0 { "▀" } else { "▄" },
        Style::default()
    );
    Ok(Rect { x, y, width: area.width, height: (time1-time0)/2 })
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

fn draw_state_horizontal (state: &Sequencer, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
    let Rect { x, y, .. } = area;
    let (time0, time1) = state.time_axis;
    let (note0, note1) = state.note_axis;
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
        let time_start = step as u32 * state.ppq as u32;
        let time_end   = (step + 1) as u32 * state.ppq as u32;
        for (i, (t, events)) in state.sequence.range(time_start..time_end).enumerate() {
            if events.len() > 0 {
                buf.set_string(x + 5 + step as u16, y, "█", bw);
            }
        }
    }
    buf.set_string(
        x + 5 + state.time_cursor,
        y + state.note_cursor / 2,
        if state.note_cursor % 2 == 0 { "▀" } else { "▄" },
        Style::default()
    );
    Ok(Rect { x, y, width: time1 - time0 + 6, height: 32.max(note1 - note0) / 2 })
}

pub fn handle (state: &mut Sequencer, event: &AppEvent) -> Result<(), Box<dyn Error>> {
    match event {
        AppEvent::Input(Event::Key(event)) => {
            for (code, _, _, command) in COMMANDS.iter() {
                if *code == event.code {
                    command(state);
                    break
                }
            }
        },
        _ => {}
    };
    Ok(())
}

const COMMANDS: [(KeyCode, &'static str, &'static str, &'static dyn Fn(&mut Sequencer));18] = [
    (KeyCode::Up,        "cursor_up",    "move cursor up",           &cursor_up),
    (KeyCode::Down,      "cursor_down",  "move cursor down",         &cursor_down),
    (KeyCode::Left,      "cursor_left",  "move cursor left",         &cursor_left),
    (KeyCode::Right,     "cursor_right", "move cursor right",        &cursor_right),
    (KeyCode::Char(']'), "cursor_inc",   "increase note duration",   &cursor_inc),
    (KeyCode::Char('['), "cursor_dec",   "decrease note duration",   &cursor_dec),
    (KeyCode::Char('`'), "mode_next",    "next view mode",           &mode_next),
    (KeyCode::Tab,       "mode_prev",    "previous view mode",       &mode_prev),
    (KeyCode::Char('+'), "zoom_in",      "Zoom in",                  &nop),
    (KeyCode::Char('-'), "zoom_out",     "Zoom out",                 &nop),
    (KeyCode::Char('a'), "note_add",     "Add note",                 &note_add),
    (KeyCode::Char('d'), "note_del",     "Delete note",              &note_del),
    (KeyCode::CapsLock,  "advance",      "Toggle auto advance",      &nop),
    (KeyCode::Char('w'), "rest",         "Advance by note duration", &nop),
    (KeyCode::Char('r'), "record",       "Toggle recodring",         &toggle_record),
    (KeyCode::Char('o'), "overdub",      "Toggle overdub",           &toggle_overdub),
    (KeyCode::Char('p'), "play",         "Toggle play/pause",        &toggle_play),
    (KeyCode::Char('s'), "stop",         "Stop and rewind",          &nop),
];

fn nop (_: &mut Sequencer) {
}
fn note_add (s: &mut Sequencer) {
    let pos   = s.transport.query().unwrap().pos;
    let usecs = Frame(pos.frame()).to_usec(&s.rate).0;
    let steps = usecs / s.tempo.usec_per_step(s.divisions as u64).0;
    let step  = (s.time_axis.0 + s.time_cursor) as u32;
    let start = (step as u64 * s.ppq / s.divisions) as u32;
    let end   = ((step + 1) as u64 * s.ppq / s.divisions) as u32;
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
fn cursor_up (s: &mut Sequencer) {
    let time = s.time_axis.1 - s.time_axis.0;
    let note = s.note_axis.1 - s.note_axis.0;
    match s.mode {
        SequencerView::Vertical   => { s.time_cursor = ((time + s.time_cursor) - 1) % time },
        SequencerView::Horizontal => { s.note_cursor = ((note + s.note_cursor) - 1) % note },
        _ => unimplemented!()
    }
}
fn cursor_down (s: &mut Sequencer) {
    let time = s.time_axis.1 - s.time_axis.0;
    let note = s.note_axis.1 - s.note_axis.0;
    match s.mode {
        SequencerView::Vertical   => { s.time_cursor = ((time + s.time_cursor) + 1) % time },
        SequencerView::Horizontal => { s.note_cursor = ((note + s.note_cursor) + 1) % note },
        _ => unimplemented!()
    }
}
fn cursor_left (s: &mut Sequencer) {
    let time = s.time_axis.1 - s.time_axis.0;
    let note = s.note_axis.1 - s.note_axis.0;
    match s.mode {
        SequencerView::Vertical   => { s.note_cursor = ((note + s.note_cursor) - 1) % note }, 
        SequencerView::Horizontal => { s.time_cursor = ((time + s.time_cursor) - 1) % time },
        _ => unimplemented!()
    }
}
fn cursor_right (s: &mut Sequencer) {
    let time = s.time_axis.1 - s.time_axis.0;
    let note = s.note_axis.1 - s.note_axis.0;
    match s.mode {
        SequencerView::Vertical   => { s.note_cursor = ((note + s.note_cursor) + 1) % note },
        SequencerView::Horizontal => { s.time_cursor = ((time + s.time_cursor) + 1) % time },
        _ => unimplemented!()
    }
}
fn cursor_inc (s: &mut Sequencer) {
    //s.cursor.2 = s.cursor.2 + 1
}
fn cursor_dec (s: &mut Sequencer) {
    //if s.cursor.2 > 0 { s.cursor.2 = s.cursor.2 - 1 }
}
fn mode_next (s: &mut Sequencer) {
    s.mode = SequencerView::Horizontal
}
fn mode_prev (s: &mut Sequencer) {
    s.mode = SequencerView::Vertical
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
