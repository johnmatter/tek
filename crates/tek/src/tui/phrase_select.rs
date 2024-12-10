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
    let border_bg    = if *focused {TuiTheme::border_bg()} else {TuiTheme::null()};
    let border_color = if *focused {TuiTheme::bo1()} else {TuiTheme::bo2()};
    let border       = Lozenge(Style::default().bg(border_bg).fg(border_color));
    let title_color  = if phrase.is_some() {
        TuiTheme::g(200)
    } else if *focused {
        TuiTheme::ti1()
    } else {
        TuiTheme::ti2()
    };
    Tui::fixed_y(2, lay!(move|add|{
        if phrase.is_none() {
            add(&Tui::fill_x(border))?;
        }
        add(&Tui::push_x(1, Tui::fg(title_color, *title)))?;
        add(&Tui::push_y(0, Tui::fill_xy(Layers::new(move|add|{
            if let Some((instant, Some(phrase))) = phrase {
                let Phrase { ref name, color, length, .. } = *phrase.read().unwrap();
                add(&Tui::pull_y(0, Tui::inset_x(0, Tui::bg(color.dark.rgb, Tui::fill_x(col!([
                    Tui::fill_x(lay!([
                        Tui::fill_x(Tui::at_w(Tui::fg(TuiTheme::g(255), format!(" ")))),
                        Tui::fill_x(Tui::at_e(Tui::fg(TuiTheme::g(255), PhraseLength::new(length, None))))
                    ])),
                    Tui::bold(true, Tui::fg(TuiTheme::g(255), format!(" {name}")))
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
