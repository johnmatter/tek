use crate::*;

pub struct PhraseSelector {
    pub(crate) title:   &'static str,
    pub(crate) phrase:  Option<(Moment, Option<Arc<RwLock<Phrase>>>)>,
    pub(crate) focused: bool,
    pub(crate) entered: bool,
}

// TODO: Display phrases always in order of appearance
render!(|self: PhraseSelector|{
    let Self { title, phrase, focused, entered } = self;
    let border_bg    = if *focused {Color::Rgb(40, 50, 30)} else { Color::Reset };
    let border_color = if *focused {Color::Rgb(100, 110, 40)} else {Color::Rgb(70, 80, 50)};
    let border       = Lozenge(Style::default().bg(border_bg).fg(border_color));
    let title_color  = if phrase.is_some() {
        Color::Rgb(200,200,200)
    } else if *focused {
        Color::Rgb(150, 160, 90)
    } else {
        Color::Rgb(120, 130, 100)
    };
    Tui::fixed_y(2, lay!(move|add|{
        //if phrase.is_none() {
        add(&Tui::fill_x(border))?;
        //}
        add(&Tui::push_x(1, Tui::fg(title_color, *title)))?;
        add(&Tui::push_y(0, Tui::fill_xy(Layers::new(move|add|{
            if let Some((instant, Some(phrase))) = phrase {
                let Phrase { ref name, color, length, .. } = *phrase.read().unwrap();
                add(&Tui::pull_y(0, Tui::inset_x(0, Tui::bg(color.dark.rgb, Tui::fill_x(col!([
                    Tui::fill_x(lay!([
                        Tui::fill_x(Tui::at_w(Tui::fg(Color::Rgb(255,255,255), format!(" ")))),
                        Tui::fill_x(Tui::at_e(Tui::fg(Color::Rgb(255,255,255), PhraseLength::new(length, None))))
                    ])),
                    Tui::bold(true, Tui::fg(Color::Rgb(255,255,255), format!(" {name}")))
                ]))))))?;
            }
            Ok(())
        }))))
    }))
});

impl PhraseSelector {
    pub fn play_phrase <T: HasPlayPhrase> (
        state:   &T,
        focused: bool,
        entered: bool,
    ) -> Self {
        Self {
            focused,
            entered: focused && entered,
            phrase:  state.play_phrase().clone(),
            title:   "Now:",
        }
    }
    pub fn next_phrase <T: HasPlayPhrase> (
        state:   &T,
        focused: bool,
        entered: bool,
    ) -> Self {
        Self {
            focused,
            entered: focused && entered,
            phrase:  state.next_phrase().clone(),
            title:   "Next:",
        }
    }
    pub fn edit_phrase (
        phrase: &Option<Arc<RwLock<Phrase>>>,
        focused: bool,
        entered: bool,
    ) -> Self {
        Self {
            focused,
            entered: focused && entered,
            phrase:  Some((Moment::default(), phrase.clone())),
            title:   "Edit:",
        }
    }
}
