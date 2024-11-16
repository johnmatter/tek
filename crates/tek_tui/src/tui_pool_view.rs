use crate::*;

impl Widget for TransportTui {
    type Engine = Tui;
    fn layout (&self, to: [u16;2]) -> Perhaps<[u16;2]> {
        TransportView(&self, Default::default()).layout(to)
    }
    fn render (&self, to: &mut TuiOutput) -> Usually<()> {
        TransportView(&self, Default::default()).render(to)
    }
}

// TODO: Display phrases always in order of appearance
impl Content for PhrasePoolView<Tui> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        let Self { focused, phrases, mode, .. } = self;
        let content = col!(
            (i, phrase) in phrases.iter().enumerate() => Layers::new(|add|{
                let Phrase { ref name, color, length, .. } = *phrase.read().unwrap();
                let mut length = PhraseLength::new(length, None);
                if let Some(PhrasePoolMode::Length(phrase, new_length, focus)) = mode {
                    if *focused && i == *phrase {
                        length.pulses = *new_length;
                        length.focus  = Some(*focus);
                    }
                }
                let length   = length.align_e().fill_x();
                let row1     = lay!(format!(" {i}").align_w().fill_x(), length).fill_x();
                let mut row2 = format!(" {name}");
                if let Some(PhrasePoolMode::Rename(phrase, _)) = mode {
                    if *focused && i == *phrase { row2 = format!("{row2}▄"); }
                };
                let row2 = TuiStyle::bold(row2, true);
                add(&col!(row1, row2).fill_x().bg(color.base.rgb))?;
                Ok(if *focused && i == self.phrase { add(&CORNERS)?; })
            })
        );
        let border_color = if *focused {Color::Rgb(100, 110, 40)} else {Color::Rgb(70, 80, 50)};
        let border       = Lozenge(Style::default().bg(Color::Rgb(40, 50, 30)).fg(border_color));
        let content      = content.fill_xy().bg(Color::Rgb(28, 35, 25)).border(border);
        let title_color  = if *focused {Color::Rgb(150, 160, 90)} else {Color::Rgb(120, 130, 100)};
        let upper_left   = format!("[{}] Phrases", if self.entered {"■"} else {" "});
        let upper_right  = format!("({})", phrases.len());
        lay!(
            content,
            TuiStyle::fg(upper_left.to_string(),  title_color).push_x(1).align_nw().fill_xy(),
            TuiStyle::fg(upper_right.to_string(), title_color).pull_x(1).align_ne().fill_xy(),
        )
    }
}
