use crate::*;

impl Widget for PhrasesTui {
    type Engine = Tui;
    fn layout (&self, to: [u16;2]) -> Perhaps<[u16;2]> {
        PhrasesView(&self).layout(to)
    }
    fn render (&self, to: &mut TuiOutput) -> Usually<()> {
        PhrasesView(&self).render(to)
    }
}

pub trait PhrasesViewState {
    fn focused (&self) -> bool;
    fn entered (&self) -> bool;
    fn phrases (&self) -> Vec<Arc<RwLock<Phrase>>>;
    fn phrase (&self) -> usize;
    fn mode (&self) -> Option<&PhrasesMode>;
}

impl PhrasesViewState for PhrasesTui {
    fn focused (&self) -> bool {
        todo!() 
    }
    fn entered (&self) -> bool {
        todo!()
    }
    fn phrases (&self) -> Vec<Arc<RwLock<Phrase>>> {
        todo!()
    }
    fn phrase (&self) -> usize {
        todo!()
    }
    fn mode (&self) -> Option<&PhrasesMode> {
        &self.mode
    }
}

pub struct PhrasesView<'a, T: PhrasesViewState>(&'a T);

// TODO: Display phrases always in order of appearance
impl<'a, T: PhrasesViewState> Content for PhrasesView<'a, T> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        let focused = self.0.focused();
        let entered = self.0.entered();
        let phrases = self.0.phrases();
        let selected_phrase = self.0.phrase();
        let mode    = self.0.mode();
        let content = col!(
            (i, phrase) in phrases.iter().enumerate() => Layers::new(|add|{
                let Phrase { ref name, color, length, .. } = *phrase.read().unwrap();
                let mut length = PhraseLength::new(length, None);
                if let Some(PhrasesMode::Length(phrase, new_length, focus)) = mode {
                    if focused && i == *phrase {
                        length.pulses = *new_length;
                        length.focus  = Some(*focus);
                    }
                }
                let length   = length.align_e().fill_x();
                let row1     = lay!(format!(" {i}").align_w().fill_x(), length).fill_x();
                let mut row2 = format!(" {name}");
                if let Some(PhrasesMode::Rename(phrase, _)) = mode {
                    if focused && i == *phrase {
                        row2 = format!("{row2}▄"); 
                    }
                };
                let row2 = TuiStyle::bold(row2, true);
                add(&col!(row1, row2).fill_x().bg(color.base.rgb))?;
                if focused && i == selected_phrase {
                    add(&CORNERS)?;
                }
                Ok(())
            })
        );
        let border_color = if focused {Color::Rgb(100, 110, 40)} else {Color::Rgb(70, 80, 50)};
        let border       = Lozenge(Style::default().bg(Color::Rgb(40, 50, 30)).fg(border_color));
        let content      = content.fill_xy().bg(Color::Rgb(28, 35, 25)).border(border);
        let title_color  = if focused {Color::Rgb(150, 160, 90)} else {Color::Rgb(120, 130, 100)};
        let upper_left   = format!("[{}] Phrases", if entered {"■"} else {" "});
        let upper_right  = format!("({})", self.0.phrases().len());
        lay!(
            content,
            TuiStyle::fg(upper_left.to_string(),  title_color).push_x(1).align_nw().fill_xy(),
            TuiStyle::fg(upper_right.to_string(), title_color).pull_x(1).align_ne().fill_xy(),
        )
    }
}
