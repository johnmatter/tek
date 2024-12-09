use crate::*;

pub trait StatusBar: Render<Tui> {
    type State: Send + Sync;
    fn hotkey_fg () -> Color where Self: Sized;
    fn update (&mut self, state: &Self::State) where Self: Sized;
    fn command (commands: &[[impl Render<Tui>;3]])
        -> impl Render<Tui> + '_
    where
        Self: Sized
    {
        let hotkey_fg = Self::hotkey_fg();
        row!([a, b, c] in commands.iter() => {
            row!([a, Tui::fg(hotkey_fg, Tui::bold(true, b)), c])
        })
        //Tui::reduce(commands.iter(), |prev, [a, b, c]|
            //Tui::to_east(prev,
            //Tui::to_east(a,
            //Tui::to_east(Tui::fg(hotkey_fg, Tui::bold(true, b)),
            //c))))
    }

    fn with <'a> (state: &'a Self::State, content: impl Render<Tui>) -> impl Render<Tui>
        where Self: Sized, &'a Self::State: Into<Self>
    {
        Tui::to_north(state.into(), content)
    }
}
