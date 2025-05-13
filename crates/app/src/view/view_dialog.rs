use crate::*;

pub(crate) fn view_dialog (app: &App) -> impl Content<TuiOut> + use<'_> {
    When::new(app.dialog.is_some(), Bsp::b(
        "",
        Fixed::xy(70, 23, Tui::fg_bg(Rgb(255,255,255), Rgb(16,16,16), Bsp::b(
            Repeat(" "),
            Outer(true, Style::default().fg(Tui::g(96)))
                .enclose(app.dialog.as_ref().map(|dialog|match dialog {
                    Dialog::Menu => app.view_dialog_menu().boxed(),
                    Dialog::Help => app.view_dialog_help().boxed(),
                    Dialog::Save => app.view_dialog_save().boxed(),
                    Dialog::Load => app.view_dialog_load().boxed(),
                    Dialog::Options => app.view_dialog_options().boxed(),
                    Dialog::Device(index) => app.view_dialog_device(*index).boxed(),
                    Dialog::Message(message) => app.view_dialog_message(message).boxed(),
                }))
        )))
    ))
}

impl App {
    pub fn view_dialog_menu (&self) -> impl Content<TuiOut> {
        let options = ||["Projects", "Settings", "Help", "Quit"].iter();
        let option  = |a,i|Tui::fg(Rgb(255,255,255), format!("{}", a));
        Bsp::s(Tui::bold(true, "tek!"), Bsp::s("", Map::south(1, options, option)))
    }
    pub fn view_dialog_help <'a> (&'a self) -> impl Content<TuiOut> + use<'a> {
        //let bindings = ;
        //let binding = ;[> Bsp::e(
            //Fixed::x(15, Align::w(Tui::bold(true, Tui::fg(Rgb(255,192,0), if let Some(Token {
                //value: Value::Sym(key), ..
            //}) = binding.next() {
                //Some(key.to_string())
            //} else {
                //None
            //})))),
            //Bsp::e(" ", Tui::fg(Rgb(255,255,255), if let Some(Token {
                //value: Value::Key(command), ..
            //}) = binding.next() {
                //Some(command.to_string())
            //} else {
                //None
            //})),
        //);*/
        Bsp::s(Tui::bold(true, "Help"), Bsp::s("",  Map::south(1,
            ||self.config.keys.layers.iter()
                .filter_map(|a|(a.0)(self).then_some(a.1))
                .flat_map(|a|a)
                .filter_map(|x|if let Value::Exp(_, iter)=x.value{
                    Some(iter)
                } else {
                    None
                })
                .take(20),
            |mut b,i|Bsp::e(
                Min::x(30, Max::x(60, format!("?"))),
                b.next().map(|t|Min::x(16, Tui::fg(Rgb(224,64,0), format!("{}", t.value)))),
            ))))
                //format!("{b:?}")))))
            //|mut binding: TokenIter, _|Map::east(5, move||binding.clone(), |_,_|"kyp"))))
    }

    pub fn view_dialog_device (&self, index: usize) -> impl Content<TuiOut> + use<'_> {
        let choices = ||self.device_kinds().iter();
        let choice = move|label, i|
            Fill::x(Tui::bg(if i == index { Rgb(64,128,32) } else { Rgb(0,0,0) },
                Bsp::e(if i == index { "[ " } else { "  " },
                    Bsp::w(if i == index { " ]" } else { "  " },
                        label))));
        Bsp::s(Tui::bold(true, "Add device"), Map::south(1, choices, choice))
    }

    pub fn view_dialog_message <'a> (&'a self, message: &'a Message) -> impl Content<TuiOut> + use<'a> {
        Bsp::s(message, Bsp::s("", "[ OK ]"))
    }

    pub fn view_dialog_save <'a> (&'a self) -> impl Content<TuiOut> + use<'a> {
        Bsp::s(
            Fill::x(Align::w(Margin::xy(1, 1, Bsp::e(
                Tui::bold(true, " Save project: "),
                Shrink::x(3, Fixed::y(1, RepeatH("🭻"))))))),
            Outer(true, Style::default().fg(Tui::g(96)))
                .enclose(Fill::xy("todo file browser")))
    }

    pub fn view_dialog_load <'a> (&'a self) -> impl Content<TuiOut> + use<'a> {
        Bsp::s(
            Fill::x(Align::w(Margin::xy(1, 1, Bsp::e(
                Tui::bold(true, " Load project: "),
                Shrink::x(3, Fixed::y(1, RepeatH("🭻"))))))),
            Outer(true, Style::default().fg(Tui::g(96)))
                .enclose(Fill::xy("todo file browser")))
    }

    pub fn view_dialog_options <'a> (&'a self) -> impl Content<TuiOut> + use<'a> {
        "TODO"
    }
}
