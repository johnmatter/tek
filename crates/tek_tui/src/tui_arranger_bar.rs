use crate::*;

/// Status bar for arranger ap
pub enum ArrangerStatusBar {
    Transport,
    ArrangementMix,
    ArrangementTrack,
    ArrangementScene,
    ArrangementClip,
    PhrasePool,
    PhraseView,
    PhraseEdit,
}

impl StatusBar<Tui> for ArrangerStatusBar {
    fn hotkey_fg () -> Color {
        TuiTheme::hotkey_fg()
    }
}

impl ArrangerStatusBar {
    fn update <E: Engine> (&mut self, state: &ArrangerView<E>) {
        *self = match state.focused() {
            ArrangerViewFocus::Transport         => ArrangerStatusBar::Transport,
            ArrangerViewFocus::Arrangement       => match state.arrangement.selected {
                ArrangementEditorFocus::Mix        => ArrangerStatusBar::ArrangementMix,
                ArrangementEditorFocus::Track(_)   => ArrangerStatusBar::ArrangementTrack,
                ArrangementEditorFocus::Scene(_)   => ArrangerStatusBar::ArrangementScene,
                ArrangementEditorFocus::Clip(_, _) => ArrangerStatusBar::ArrangementClip,
            },
            ArrangerViewFocus::PhrasePool        => ArrangerStatusBar::PhrasePool,
            ArrangerViewFocus::PhraseEditor      => match state.sequencer.editor.entered {
                true  => ArrangerStatusBar::PhraseEdit,
                false => ArrangerStatusBar::PhraseView,
            },
        }
    }
}

impl Content for ArrangerStatusBar {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        let label = match self {
            Self::Transport        => "TRANSPORT",
            Self::ArrangementMix   => "PROJECT",
            Self::ArrangementTrack => "TRACK",
            Self::ArrangementScene => "SCENE",
            Self::ArrangementClip  => "CLIP",
            Self::PhrasePool       => "SEQ LIST",
            Self::PhraseView       => "VIEW SEQ",
            Self::PhraseEdit       => "EDIT SEQ",
        };
        let status_bar_bg = TuiTheme::status_bar_bg();
        let mode_bg = TuiTheme::mode_bg();
        let mode_fg = TuiTheme::mode_fg();
        let mode    = TuiStyle::bold(format!(" {label} "), true).bg(mode_bg).fg(mode_fg);
        let commands = match self {
            Self::ArrangementMix => Self::command(&[
                ["", "c",     "olor"],
                ["", "<>",    "resize"],
                ["", "+-",    "zoom"],
                ["", "n",     "ame/number"],
                ["", "Enter", " stop all"],
            ]),
            Self::ArrangementClip => Self::command(&[
                ["",   "g",    "et"],
                ["",   "s",    "et"],
                ["",   "a",    "dd"],
                ["",   "i",    "ns"],
                ["",   "d",    "up"],
                ["",   "e",    "dit"],
                ["",   "c",    "olor"],
                ["re", "n",    "ame"],
                ["",   ",.",   "select"],
                ["", "Enter",  " launch"],
            ]),
            Self::ArrangementTrack => Self::command(&[
                ["re", "n",     "ame"],
                ["",   ",.",    "resize"],
                ["",   "<>",    "move"],
                ["",   "i",     "nput"],
                ["",   "o",     "utput"],
                ["",   "m",     "ute"],
                ["",   "s",     "olo"],
                ["",   "Del",   "ete"],
                ["",   "Enter", " stop"],
            ]),
            Self::ArrangementScene => Self::command(&[
                ["re", "n",     "ame"],
                ["",   "Del",   "ete"],
                ["",   "Enter", " launch"],
            ]),
            Self::PhrasePool => Self::command(&[
                ["",     "a",   "ppend"],
                ["",     "i",   "nsert"],
                ["",     "d",   "uplicate"],
                ["",     "Del", "ete"],
                ["",     "c",   "olor"],
                ["re",   "n",   "ame"],
                ["leng", "t",   "h"],
                ["",     ",.",  "move"],
                ["",     "+-",  "resize view"],
            ]),
            Self::PhraseView => Self::command(&[
                ["", "enter",            " edit"],
                ["", "arrows/pgup/pgdn", " scroll"],
                ["", "+=",               "zoom"],
            ]),
            Self::PhraseEdit => Self::command(&[
                ["", "esc", " exit"],
                ["", "a",   "ppend"],
                ["", "s",   "et"],
                ["", "][",  "length"],
                ["", "+-",  "zoom"],
            ]),
            _ => Self::command(&[])
        };
        //let commands = commands.iter().reduce(String::new(), |s, (a, b, c)| format!("{s} {a}{b}{c}"));
        row!(mode, commands).fill_x().bg(status_bar_bg)
    }
}

//pub fn arranger_menu_bar () -> MenuBar {
    //use ArrangementEditorCommand as Cmd;
    //use ArrangementCommand       as Edit;
    //use ArrangementEditorFocus   as Focus;
    //use ArrangementTrackCommand  as Track;
    //use ArrangementClipCommand   as Clip;
    //use ArrangementSceneCommand  as Scene;
    //use TransportCommand         as Transport;
    //MenuBar::new()
        //.add({
            //use ArrangementCommand::*;
            //Menu::new("File")
                //.cmd("n", "New project",       ArrangerViewCommand::Arrangement(New))
                //.cmd("l", "Load project",      ArrangerViewCommand::Arrangement(Load))
                //.cmd("s", "Save project",      ArrangerViewCommand::Arrangement(Save))
        //})
        //.add({
            //Menu::new("Transport")
                //.cmd("p", "Play",              TransportCommand::Transport(Play(None)))
                //.cmd("P", "Play from start",   TransportCommand::Transport(Play(Some(0))))
                //.cmd("s", "Pause",             TransportCommand::Transport(Stop(None)))
                //.cmd("S", "Stop and rewind",   TransportCommand::Transport(Stop(Some(0))))
        //})
        //.add({
            //use ArrangementCommand::*;
            //Menu::new("Track")
                //.cmd("a", "Append new",        ArrangerViewCommand::Arrangement(AddTrack))
                //.cmd("i", "Insert new",        ArrangerViewCommand::Arrangement(AddTrack))
                //.cmd("n", "Rename",            ArrangerViewCommand::Arrangement(AddTrack))
                //.cmd("d", "Delete",            ArrangerViewCommand::Arrangement(AddTrack))
                //.cmd(">", "Move up",           ArrangerViewCommand::Arrangement(AddTrack))
                //.cmd("<", "Move down",         ArrangerViewCommand::Arrangement(AddTrack))
        //})
        //.add({
            //use ArrangementCommand::*;
            //Menu::new("Scene")
                //.cmd("a", "Append new",        ArrangerViewCommand::Arrangement(AddScene))
                //.cmd("i", "Insert new",        ArrangerViewCommand::Arrangement(AddTrack))
                //.cmd("n", "Rename",            ArrangerViewCommand::Arrangement(AddTrack))
                //.cmd("d", "Delete",            ArrangerViewCommand::Arrangement(AddTrack))
                //.cmd(">", "Move up",           ArrangerViewCommand::Arrangement(AddTrack))
                //.cmd("<", "Move down",         ArrangerViewCommand::Arrangement(AddTrack))
        //})
        //.add({
            //use PhraseRenameCommand as Rename;
            //use PhraseLengthCommand as Length;
            //Menu::new("Phrase")
                //.cmd("a", "Append new",        PhrasePoolCommand::Phrases(Append))
                //.cmd("i", "Insert new",        PhrasePoolCommand::Phrases(Insert))
                //.cmd("n", "Rename",            PhrasePoolCommand::Phrases(Rename(Rename::Begin)))
                //.cmd("t", "Set length",        PhrasePoolCommand::Phrases(Length(Length::Begin)))
                //.cmd("d", "Delete",            PhrasePoolCommand::Phrases(Delete))
                //.cmd("l", "Load from MIDI...", PhrasePoolCommand::Phrases(Import))
                //.cmd("s", "Save to MIDI...",   PhrasePoolCommand::Phrases(Export))
                //.cmd(">", "Move up",           PhrasePoolCommand::Phrases(MoveUp))
                //.cmd("<", "Move down",         PhrasePoolCommand::Phrases(MoveDown))
        //})
//}
