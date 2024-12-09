            //]))
use crate::*;

impl Content for SequencerTui {
    type Engine = Tui;
    fn content (&self) -> impl Render<Engine = Tui> {
        let play = PhraseSelector::play_phrase(
            &self.player,
            self.focused() == SequencerFocus::PhrasePlay,
            self.entered()
        );
        let next = PhraseSelector::next_phrase(
            &self.player,
            self.focused() == SequencerFocus::PhraseNext,
            self.entered()
        );
        Stack::Up(
            SequencerStatusBar::from(self),
            Stack::Down(
                TransportView::from(self),
                Min::Y(20, Split::Right(20,
                    Stack::Down(
                        play.fixed_y(4),
                        Stack::Down(
                            next.fixed_y(4),
                            PhraseListView::from(self)
                        )
                    ),
                    PhraseView::from(self),
                ))
            ),
        )
    }
}

impl Content for SequencerStatusBar {
    type Engine = Tui;
    fn content (&self) -> impl Render<Engine = Tui> {
        let orange = Color::Rgb(255,128,0);
        let yellow = Color::Rgb(255,255,0);
        let black  = Color::Rgb(0,0,0);
        let modeline =
            //Stack::Right(
                widget(&self.mode).bg(orange).fg(black).bold(true)
                //row!((prefix, hotkey, suffix) in self.help => {
                    //row!(" ", *prefix, TuiStyle::fg(*hotkey, yellow), *suffix)
                //})
            //)
                .bg(Color::Rgb(100,100,100));
        let statusbar =
            Stack::Right(
                widget(&self.cpu).fg(orange),
                Fill::X(Align::SE(Both(
                    Background(Color::Rgb(50,50,50)),
                    Stack::Right(
                        widget(&self.res).fg(orange),
                        widget(&self.size).fg(orange)
                    )))));
        if self.width > 60 {
            return Stack::Right(modeline, statusbar);
        }
        if self.width > 0 {
            return Stack::Down(modeline, statusbar);
        }
        return Stack::None
    }
}

//struct Either<A: Render<Engine = Tui>, B: Render<Engine = Tui>>(bool, A, B);

//impl<A: Render<Engine = Tui>, B: Render<Engine = Tui>> Content for Either<A, B> {
    //type Engine = Tui;
    //fn content (&self) -> impl Render<Engine = Tui> {
        //if self.0 { self.2.content() } else { self.1.content() }
    //}
//}

struct Both<A: Render<Engine = Tui>, B: Render<Engine = Tui>>(A, B);

impl<A: Render<Engine = Tui>, B: Render<Engine = Tui>> Render for Both<A, B> {
    type Engine = Tui;
    fn render (&self, to: &mut TuiOutput) -> Usually<()> {
        self.0.render(to)?;
        self.1.render(to)?;
        Ok(())
    }
}

struct Layers<'a, const N: usize>(Collect<'a, Tui, N>);

impl<'a, const N: usize> Render for Layers<'a, N> {
    type Engine = Tui;
    fn render (&self, to: &mut TuiOutput) -> Usually<()> {
        for item in self.0.iter() {
            item.render(to)?;
        }
        Ok(())
    }
}

//impl<'a> Content for Layers<'a> {
    //type Engine = Tui;
    //fn content (&self) -> impl Render<Engine = Tui> {
        //self
    //}
//}

enum Stack<A: Render<Engine = Tui>, B: Render<Engine = Tui>> {
    None,
    Up(A, B),
    Down(A, B),
    Left(A, B),
    Right(A, B),
}

impl<A: Render<Engine = Tui>, B: Render<Engine = Tui>> Content for Stack<A, B> {
    type Engine = Tui;
    fn content (&self) -> impl Render<Engine = Tui> {
        todo!();
        self
    }
}

enum Split<A: Render<Engine = Tui>, B: Render<Engine = Tui>> {
    Up(usize, A, B),
    Down(usize, A, B),
    Left(usize, A, B),
    Right(usize, A, B),
}

impl<A: Render<Engine = Tui>, B: Render<Engine = Tui>> Content for Split< A, B> {
    type Engine = Tui;
    fn content (&self) -> impl Render<Engine = Tui> {
        todo!();
        self
    }
}
