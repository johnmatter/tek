use crate::*;

pub struct PhraseListView<'a> {
    pub(crate) title:   &'static str,
    pub(crate) focused: bool,
    pub(crate) entered: bool,
    pub(crate) phrases: &'a Vec<Arc<RwLock<Phrase>>>,
    pub(crate) index:   usize,
    pub(crate) mode:    &'a Option<PhrasesMode>
}

impl<'a, T: HasPhraseList> From<&'a T> for PhraseListView<'a> {
    fn from (state: &'a T) -> Self {
        Self {
            title:     "Phrases",
            focused:   state.phrases_focused(),
            entered:   state.phrases_entered(),
            phrases:   state.phrases(),
            index:     state.phrase_index(),
            mode:      state.phrases_mode(),
        }
    }
}

// TODO: Display phrases always in order of appearance
impl<'a> Content for PhraseListView<'a> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        let Self { title, focused, entered, phrases, index, mode } = self;
        let content = Stack::down(move|add|match mode {
            Some(PhrasesMode::Import(_, ref browser)) => {
                add(browser)
            },
            Some(PhrasesMode::Export(_, ref browser)) => {
                add(browser)
            },
            _ => {
                for (i, phrase) in phrases.iter().enumerate() {
                    add(&Layers::new(|add|{
                        let Phrase { ref name, color, length, .. } = *phrase.read().unwrap();
                        let mut length = PhraseLength::new(length, None);
                        if let Some(PhrasesMode::Length(phrase, new_length, focus)) = mode {
                            if *focused && i == *phrase {
                                length.pulses = *new_length;
                                length.focus  = Some(*focus);
                            }
                        }
                        let length   = length.align_e().fill_x();
                        let row1     = lay!(format!(" {i}").align_w().fill_x(), length).fill_x();
                        let mut row2 = format!(" {name}");
                        if let Some(PhrasesMode::Rename(phrase, _)) = mode {
                            if *focused && i == *phrase {
                                row2 = format!("{row2}▄"); 
                            }
                        };
                        let row2 = TuiStyle::bold(row2, true);
                        add(&col!(row1, row2).fill_x().bg(color.base.rgb))?;
                        if *focused && i == *index {
                            add(&CORNERS)?;
                        }
                        Ok(())
                    }))?;
                }
                Ok(())
            }
        });
        let border_color = if *focused {Color::Rgb(100, 110, 40)} else {Color::Rgb(70, 80, 50)};
        let border       = Lozenge(Style::default().bg(Color::Rgb(40, 50, 30)).fg(border_color));
        let content      = content.fill_xy().bg(Color::Rgb(28, 35, 25)).border(border);
        let title_color  = if *focused {Color::Rgb(150, 160, 90)} else {Color::Rgb(120, 130, 100)};
        let upper_left   = format!("[{}] {title}", if *entered {"■"} else {" "});
        let upper_right  = format!("({})", phrases.len());
        lay!(
            content,
            TuiStyle::fg(upper_left.to_string(),  title_color).push_x(1).align_nw().fill_xy(),
            TuiStyle::fg(upper_right.to_string(), title_color).pull_x(1).align_ne().fill_xy(),
        )
    }
}
