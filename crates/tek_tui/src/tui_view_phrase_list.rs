use crate::*;

impl Widget for PhrasesModel {
    type Engine = Tui;
    fn layout (&self, to: [u16;2]) -> Perhaps<[u16;2]> {
        PhraseListView(self).layout(to)
    }
    fn render (&self, to: &mut TuiOutput) -> Usually<()> {
        PhraseListView(self).render(to)
    }
}

pub struct PhraseListView<'a, T: PhraseListViewState>(pub &'a T);

// TODO: Display phrases always in order of appearance
impl<'a, T: PhraseListViewState> Content for PhraseListView<'a, T> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        let focused = self.0.phrases_focused();
        let entered = self.0.phrases_entered();
        let mode    = self.0.phrases_mode();
        let content = Stack::down(move|add|match mode {
            Some(PhrasesMode::Import(_, ref browser)) => {
                add(browser)
            },
            Some(PhrasesMode::Export(_, ref browser)) => {
                add(browser)
            },
            _ => {
                let phrases  = self.0.phrases();
                let selected = self.0.phrase_index();
                for (i, phrase) in phrases.iter().enumerate() {
                    add(&Layers::new(|add|{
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
                        if focused && i == selected {
                            add(&CORNERS)?;
                        }
                        Ok(())
                    }))?;
                }
                Ok(())
            }
        });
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

pub trait PhraseListViewState: Send + Sync {
    fn phrases_focused (&self) -> bool;
    fn phrases_entered (&self) -> bool;
    fn phrases (&self) -> &Vec<Arc<RwLock<Phrase>>>;
    fn phrase_index (&self) -> usize;
    fn phrases_mode (&self) -> &Option<PhrasesMode>;
}

macro_rules! impl_phrases_view_state {
    ($Struct:ident $(:: $field:ident)* [$self1:ident: $focus:expr] [$self2:ident: $enter:expr]) => {
        impl PhraseListViewState for $Struct {
            fn phrases_focused (&$self1) -> bool {
                $focus
            }
            fn phrases_entered (&$self2) -> bool {
                $enter
            }
            fn phrases (&self) -> &Vec<Arc<RwLock<Phrase>>> {
                &self$(.$field)*.phrases
            }
            fn phrase_index (&self) -> usize {
                self$(.$field)*.phrase.load(Ordering::Relaxed)
            }
            fn phrases_mode (&self) -> &Option<PhrasesMode> {
                &self$(.$field)*.mode
            }
        }
    }
}

impl_phrases_view_state!(PhrasesModel
    [self: false]
    [self: false]
);
impl_phrases_view_state!(SequencerTui::phrases
    [self: self.focused() == AppFocus::Content(SequencerFocus::Phrases)]
    [self: self.focused() == AppFocus::Content(SequencerFocus::Phrases)]
);
impl_phrases_view_state!(ArrangerTui::phrases
    [self: self.focused() == AppFocus::Content(ArrangerFocus::Phrases)]
    [self: self.focused() == AppFocus::Content(ArrangerFocus::Phrases)]
);
