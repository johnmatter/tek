use crate::*;
impl Content for Sequencer<Tui> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        Stack::down(move|add|{
            add(&self.transport)?;
            add(&self.phrases.clone()
                .split(Direction::Right, 20, &self.editor as &dyn Widget<Engine = Tui>)
                .min_y(20))
        })
    }
}
// TODO: Display phrases always in order of appearance
impl Content for PhrasePool<Tui> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        let content = col!(
            (i, phrase) in self.phrases.iter().enumerate() => Layers::new(|add|{

                let Phrase { ref name, color, length, .. } = *phrase.read().unwrap();

                let row1 = lay!(format!(" {i}").align_w().fill_x(),
                    if let Some(PhrasePoolMode::Length(phrase, new_length, focus)) = self.mode {
                        if self.focused && i == phrase {
                            PhraseLength::new(new_length, Some(focus))
                        } else {
                            PhraseLength::new(length, None)
                        }
                    } else {
                        PhraseLength::new(length, None)
                    }.align_e().fill_x()
                ).fill_x();

                let row2 = if let Some(PhrasePoolMode::Rename(phrase, _)) = self.mode {
                    if self.focused && i == phrase {
                        format!(" {}▄", name)
                    } else {
                        format!(" {}", name)
                    }
                } else {
                    format!(" {}", name)
                };

                add(&col!(row1, row2).fill_x().bg(if i == self.phrase {
                    color //Color::Rgb(40, 50, 30)
                } else {
                    color //Color::Rgb(28, 35, 25)
                }))?;

                if self.focused && i == self.phrase { add(&CORNERS)?; }

                Ok(())
            })
        )
            .fill_xy()
            .bg(Color::Rgb(28, 35, 25))
            .border(Lozenge(Style::default()
                .bg(Color::Rgb(40, 50, 30))
                .fg(if self.focused {
                    Color::Rgb(100, 110, 40)
                } else {
                    Color::Rgb(70, 80, 50)
                })));
        lay!(content, TuiStyle::fg("Phrases", if self.focused {
            Color::Rgb(150, 160, 90)
        } else {
            Color::Rgb(120, 130, 100)
        }).push_x(1))
    }
}
impl Content for PhraseEditor<Tui> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        let Self { focused, entered, time_axis, note_axis, keys, phrase, buffer, .. } = self;
        //let field_bg = Color::Rgb(28, 35, 25);
        //let toolbar = Stack::down(move|add|{
            ////let name = format!("{:>9}", self.name.read().unwrap().as_str());
            ////add(&col!("Track:", TuiStyle::bg(name.as_str(), field_bg)))?;
            //if let Some(phrase) = &self.phrase {
                //let phrase     = phrase.read().unwrap();
                //let length     = format!("{}q{}p", phrase.length / PPQ, phrase.length % PPQ);
                //let length     = format!("{:>9}", &length);
                //let loop_on    = format!("{:>9}", if phrase.loop_on { "on" } else { "off" });
                //let loop_start = format!("{:>9}", phrase.loop_start);
                //let loop_end   = format!("{:>9}", phrase.loop_length);
                //add(&"")?;
                //add(&col!("Length:",    TuiStyle::bg(length.as_str(),     field_bg)))?;
                //add(&col!("Loop:",      TuiStyle::bg(loop_on.as_str(),    field_bg)))?;
                //add(&col!("L. start:",  TuiStyle::bg(loop_start.as_str(), field_bg)))?;
                //add(&col!("L. length:", TuiStyle::bg(loop_end.as_str(),   field_bg)))?;
            //}
            //Ok(())
        //}).min_x(10);
        let piano_roll = lay!(
            // keys
            CustomWidget::new(|_|Ok(Some([32u16,4u16])), |to: &mut TuiOutput|{
                if to.area().h() < 2 { return Ok(()) }
                Ok(to.buffer_update(to.area().set_w(5), &|cell, x, y|{
                    let y = y + note_axis.start as u16;
                    if x < keys.area.width && y < keys.area.height {
                        *cell = keys.get(x, y).clone()
                    }
                }))
            }).fill_y(),
            // playhead
            CustomWidget::new(|_|Ok(Some([32u16,2u16])), |to: &mut TuiOutput|{
                if let Some(phrase) = phrase {
                    let time_0 = time_axis.start;
                    let time_z = time_axis.scale;
                    let now    = 0; // TODO FIXME: self.now % phrase.read().unwrap().length;
                    let [x, y, width, _] = to.area();
                    let x2 = x as usize + Self::H_KEYS_OFFSET;
                    let x3 = x as usize + width as usize;
                    for x in x2..x3 {
                        let step = (time_0 + x2) * time_z;
                        let next_step = (time_0 + x2 + 1) * time_z;
                        to.blit(&"-", x as u16, y, Some(PhraseEditor::<Tui>::style_timer_step(
                            now, step as usize, next_step as usize
                        )));
                    }
                }
                Ok(())
            }).fill_x(),
            // notes
            CustomWidget::new(|_|Ok(Some([32u16,4u16])), |to: &mut TuiOutput|{
                let offset = Self::H_KEYS_OFFSET as u16;
                if to.area().h() < 2 || to.area().w() < offset { return Ok(()) }
                let area = to.area().push_x(offset).shrink_x(offset);
                Ok(to.buffer_update(area, &move |cell, x, y|{
                    cell.set_bg(Color::Rgb(20, 20, 20));
                    let src_x = ((x as usize + time_axis.start) * time_axis.scale) as usize;
                    let src_y = (y as usize + note_axis.start) as usize;
                    if src_x < buffer.width && src_y < buffer.height - 1 {
                        let src = buffer.get(src_x, buffer.height - src_y);
                        src.map(|src|{ cell.set_symbol(src.symbol()); cell.set_fg(src.fg); });
                    }
                }))
            }).fill_x(),
            // note cursor
            CustomWidget::new(|_|Ok(Some([1u16,1u16])), |to: &mut TuiOutput|{
                if *entered {
                    let area = to.area();
                    if let (Some(time), Some(note)) = (time_axis.point, note_axis.point) {
                        let x = area.x() + Self::H_KEYS_OFFSET as u16 + time as u16;
                        let y = area.y() + 1 + note as u16 / 2;
                        let c = if note % 2 == 0 { "▀" } else { "▄" };
                        to.blit(&c, x, y, self.style_focus());
                    }
                }
                Ok(())
            }),
        );
        let border_color    = if *focused{Color::Rgb(100, 110, 40)}else{Color::Rgb(70, 80, 50)};
        let title_color     = if *focused{Color::Rgb(150, 160, 90)}else{Color::Rgb(120, 130, 100)};
        let border          = Lozenge(Style::default().bg(Color::Rgb(40, 50, 30)).fg(border_color));
        let content         = piano_roll.fill_x().bg(Color::Rgb(40, 50, 30)).border(border);
        let mut lower_left  = String::new();
        let mut lower_right = format!("Zoom: {}", ppq_to_name(time_axis.scale));
        if *focused {
            if *entered {
                lower_left = "[Esc] Exit edit mode  [A]ppend  [I]nsert".to_string();
                lower_right = format!("[,.] Length: ??  {}", lower_right);
            } else {
                lower_left = "[Enter] Edit notes".to_string();
                lower_right = format!("[,.] {}", lower_right);
            }
        }
        lay!(
            content,
            TuiStyle::fg("Sequencer", title_color).push_x(1).align_nw().fill_xy(),
            TuiStyle::fg(lower_left.to_string(),  title_color).push_x(1).align_sw().fill_xy(),
            TuiStyle::fg(lower_right.to_string(), title_color).pull_x(1).align_se().fill_xy(),
        )
    }
}
impl PhraseEditor<Tui> {
    const H_KEYS_OFFSET: usize = 5;
    /// Select which pattern to display. This pre-renders it to the buffer at full resolution.
    pub fn show (&mut self, phrase: Option<&Arc<RwLock<Phrase>>>) {
        if let Some(phrase) = phrase {
            self.phrase = Some(phrase.clone());
            let width = usize::MAX.min(phrase.read().unwrap().length);
            let mut buffer = BigBuffer::new(width, 64);
            let phrase = phrase.read().unwrap();
            Self::fill_seq_bg(&mut buffer, phrase.length, phrase.ppq);
            Self::fill_seq_fg(&mut buffer, &phrase);
            self.buffer = buffer;
        } else {
            self.phrase = None;
            self.buffer = Default::default();
        }
    }
    fn fill_seq_bg (buf: &mut BigBuffer, length: usize, ppq: usize) {
        for x in 0..buf.width {
            if x as usize >= length {
                break
            }
            let style = Style::default();
            buf.get_mut(x, 0).map(|cell|{
                cell.set_char('-');
                cell.set_style(style);
            });
            for y in 0 .. buf.height {
                buf.get_mut(x, y).map(|cell|{
                    cell.set_char(if ppq == 0 {
                        '·'
                    } else if x % (4 * ppq) == 0 {
                        '│'
                    } else if x % ppq == 0 {
                        '╎'
                    } else {
                        '·'
                    });
                    cell.set_fg(Color::Gray);
                    cell.modifier = Modifier::DIM;
                });
            }
        }
    }
    fn fill_seq_fg (buf: &mut BigBuffer, phrase: &Phrase) {
        let mut notes_on = [false;128];
        for x in 0..buf.width {
            if x as usize >= phrase.length {
                break
            }
            if let Some(notes) = phrase.notes.get(x as usize) {
                if phrase.percussive {
                    for note in notes {
                        match note {
                            MidiMessage::NoteOn { key, .. } =>
                                notes_on[key.as_int() as usize] = true,
                            _ => {}
                        }
                    }
                } else {
                    for note in notes {
                        match note {
                            MidiMessage::NoteOn { key, .. } =>
                                notes_on[key.as_int() as usize] = true,
                            MidiMessage::NoteOff { key, .. } =>
                                notes_on[key.as_int() as usize] = false,
                            _ => {}
                        }
                    }
                }
                for y in 0..buf.height/2 {
                    if y >= 64 {
                        break
                    }
                    if let Some(block) = half_block(
                        notes_on[y as usize * 2],
                        notes_on[y as usize * 2 + 1],
                    ) {
                        buf.get_mut(x, y).map(|cell|{
                            cell.set_char(block);
                            cell.set_fg(Color::White);
                        });
                    }
                }
                if phrase.percussive {
                    notes_on.fill(false);
                }
            }
        }
    }
    pub(crate) fn style_focus (&self) -> Option<Style> {
        Some(if self.focused {
            Style::default().green().not_dim()
        } else {
            Style::default().green().dim()
        })
    }
    pub(crate) fn style_timer_step (now: usize, step: usize, next_step: usize) -> Style {
        if step <= now && now < next_step {
            Style::default().yellow().bold().not_dim()
        } else {
            Style::default()
        }
    }
    pub fn index_to_color (&self, index: u16, default: Color) -> Color {
        let index = index as usize;
        let (notes_in, notes_out) = (self.notes_in.read().unwrap(), self.notes_out.read().unwrap());
        if notes_in[index] && notes_out[index] {
            Color::Yellow
        } else if notes_in[index] {
            Color::Red
        } else if notes_out[index] {
            Color::Green
        } else {
            default
        }
    }
}
/// Colors of piano keys
const KEY_COLORS: [(Color, Color);6] = [
    (Color::Rgb(255, 255, 255), Color::Rgb(0, 0, 0)),
    (Color::Rgb(255, 255, 255), Color::Rgb(0, 0, 0)),
    (Color::Rgb(255, 255, 255), Color::Rgb(255, 255, 255)),
    (Color::Rgb(0, 0, 0),       Color::Rgb(255, 255, 255)),
    (Color::Rgb(0, 0, 0),       Color::Rgb(255, 255, 255)),
    (Color::Rgb(0, 0, 0),       Color::Rgb(255, 255, 255)),
];
pub(crate) fn keys_vert () -> Buffer {
    let area = [0, 0, 5, 64];
    let mut buffer = Buffer::empty(Rect {
        x: area.x(), y: area.y(), width: area.w(), height: area.h()
    });
    buffer_update(&mut buffer, area, &|cell, x, y| {
        let y = 63 - y;
        match x {
            0 => {
                cell.set_char('▀');
                let (fg, bg) = KEY_COLORS[((6 - y % 6) % 6) as usize];
                cell.set_fg(fg);
                cell.set_bg(bg);
            },
            1 => {
                cell.set_char('▀');
                cell.set_fg(Color::White);
                cell.set_bg(Color::White);
            },
            2 => if y % 6 == 0 { cell.set_char('C'); },
            3 => if y % 6 == 0 { cell.set_symbol(NTH_OCTAVE[(y / 6) as usize]); },
            _ => {}
        }
    });
    buffer
}
/// Octave number (from -1 to 9)
const NTH_OCTAVE: [&'static str;11] = [
    "-1", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9"
];

impl Content for PhraseLength<Tui> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        Layers::new(move|add|{
            match self.focus {
                None => add(&row!(
                    " ", self.bars_string(),
                    ".", self.beats_string(),
                    ".", self.ticks_string(),
                    " "
                )),
                Some(PhraseLengthFocus::Bar) => add(&row!(
                    "[", self.bars_string(),
                    "]", self.beats_string(),
                    ".", self.ticks_string(),
                    " "
                )),
                Some(PhraseLengthFocus::Beat) => add(&row!(
                    " ", self.bars_string(),
                    "[", self.beats_string(),
                    "]", self.ticks_string(),
                    " "
                )),
                Some(PhraseLengthFocus::Tick) => add(&row!(
                    " ", self.bars_string(),
                    ".", self.beats_string(),
                    "[", self.ticks_string(),
                    "]"
                )),
            }
        })
    }
}
