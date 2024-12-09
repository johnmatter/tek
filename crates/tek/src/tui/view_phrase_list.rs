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
render!(|self: PhraseListView<'a>|{
    let Self { title, focused, entered, phrases, index, mode } = self;
    let border_color = if *focused {Color::Rgb(100, 110, 40)} else {Color::Rgb(70, 80, 50)};
    let title_color  = if *focused {Color::Rgb(150, 160, 90)} else {Color::Rgb(120, 130, 100)};
    let upper_left   = format!("[{}] {title}", if *entered {"■"} else {" "});
    let upper_right  = format!("({})", phrases.len());
    lay!([
        Lozenge(Style::default().bg(Color::Rgb(40, 50, 30)).fg(border_color))
            .wrap(Tui::bg(Color::Rgb(28, 35, 25), Tui::fill_xy(col!(move|add|match mode {
                Some(PhrasesMode::Import(_, ref browser)) => {
                    add(browser)
                },
                Some(PhrasesMode::Export(_, ref browser)) => {
                    add(browser)
                },
                _ => {
                    for (i, phrase) in phrases.iter().enumerate() {
                        add(&lay!(|add|{
                            let Phrase { ref name, color, length, .. } = *phrase.read().unwrap();
                            let mut length = PhraseLength::new(length, None);
                            if let Some(PhrasesMode::Length(phrase, new_length, focus)) = mode {
                                if *focused && i == *phrase {
                                    length.pulses = *new_length;
                                    length.focus  = Some(*focus);
                                }
                            }
                            let length = Tui::fill_x(Tui::at_e(length));
                            let row1   = Tui::fill_x(lay!([Tui::fill_x(Tui::at_w(format!(" {i}"))), length]));
                            let mut row2 = format!(" {name}");
                            if let Some(PhrasesMode::Rename(phrase, _)) = mode {
                                if *focused && i == *phrase {
                                    row2 = format!("{row2}▄"); 
                                }
                            };
                            let row2 = Tui::bold(true, row2);
                            add(&Tui::bg(color.base.rgb, Tui::fill_x(Tui::to_south(row1, row2))))?;
                            if *entered && i == *index {
                                add(&CORNERS)?;
                            }
                            Ok(())
                        }))?;
                    }
                    Ok(())
                }
            })))),
        Tui::fill_xy(Tui::at_nw(Tui::push_x(1, Tui::fg(title_color, upper_left.to_string())))),
        Tui::fill_xy(Tui::at_ne(Tui::pull_x(1, Tui::fg(title_color, upper_right.to_string())))),
    ])
});
