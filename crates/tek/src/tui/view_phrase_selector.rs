use crate::*;

pub struct PhraseSelector<'a> {
    pub(crate) title:   &'static str,
    pub(crate) phrase:  &'a Option<(Moment, Option<Arc<RwLock<Phrase>>>)>,
    pub(crate) focused: bool,
    pub(crate) entered: bool,
}

impl<'a> PhraseSelector<'a> {
    pub fn play_phrase <T: HasPlayPhrase> (
        state:   &'a T,
        focused: bool,
        entered: bool,
    ) -> Self {
        Self {
            focused,
            entered: focused && entered,
            phrase:  state.next_phrase(),
            title:   "Now:",
        }
    }
    pub fn next_phrase <T: HasPlayPhrase> (
        state:   &'a T,
        focused: bool,
        entered: bool,
    ) -> Self {
        Self {
            focused,
            entered: focused && entered,
            phrase:  state.next_phrase(),
            title:   "Next:",
        }
    }
}

// TODO: Display phrases always in order of appearance
render!(|self:PhraseSelector<'a>|{
    let Self { title, phrase, focused, entered } = self;
    let content = Layers::new(move|add|{
        if let Some((instant, Some(phrase))) = phrase {
            let Phrase { ref name, color, length, .. } = *phrase.read().unwrap();
            let length = PhraseLength::new(length, None);
            let length = Tui::fill_x(Tui::at_e(length));
            let row1   = Tui::fill_x(lay!([Tui::fill_x(Tui::at_w(format!(" "))), length]));
            let row2   = format!(" {name}");
            let row2   = Tui::bold(true, row2);
            add(&Tui::bg(color.base.rgb, Tui::fill_x(Tui::to_south(row1, row2))))?;
        }
        Ok(())
    });
    let border_color = if *focused {Color::Rgb(100, 110, 40)} else {Color::Rgb(70, 80, 50)};
    let border       = Lozenge(Style::default().bg(Color::Rgb(40, 50, 30)).fg(border_color));
    //let content      = Tui::bg(Color::Rgb(28, 35, 25), Tui::fill_xy(content)).border(border);
    let content      = Tui::bg(Color::Rgb(28, 35, 25), Tui::fill_xy(content));
    let title_color  = if *focused {Color::Rgb(150, 160, 90)} else {Color::Rgb(120, 130, 100)};
    Tui::over(
        border.wrap(content),
        Tui::fill_xy(Tui::at_nw(Tui::push_x(1, Tui::fg(title_color, *title)))),
    )
});
