use crate::*;

#[derive(Clone, PartialEq)]
pub enum ArrangerCommand {
    Focus(FocusCommand),
    Transport(TransportCommand),
    Phrases(PhrasePoolCommand),
    Editor(PhraseEditorCommand),
    Arrangement(ArrangementCommand),
}
#[derive(Clone, PartialEq)]
pub enum ArrangementCommand {
    New,
    Load,
    Save,
    ToggleViewMode,
    Delete,
    Activate,
    Increment,
    Decrement,
    ZoomIn,
    ZoomOut,
    MoveBack,
    MoveForward,
    RandomColor,
    Put,
    Get,
    AddScene,
    AddTrack,
    ToggleLoop,
    GoUp,
    GoDown,
    GoLeft,
    GoRight,
}
impl<E: Engine> Command<Arranger<E>> for ArrangerCommand {
    fn execute (self, state: &mut Arranger<E>) -> Perhaps<Self> {
        use ArrangerCommand::*;
        use FocusCommand::*;
        match self {
            Focus(command) => match command {
                Next  => { state.focus_next();  },
                Prev  => { state.focus_prev();  },
                Up    => { state.focus_up();    },
                Down  => { state.focus_down();  },
                Left  => { state.focus_left();  },
                Right => { state.focus_right(); },
                Enter => { unimplemented!()     },
                Exit  => { unimplemented!()     },
            },
            Transport(cmd) => if let Some(ref transport) = state.transport {
                return cmd.execute(&mut*transport.write().unwrap()).map(|x|x.map(Transport))
            },
            Phrases(cmd) => {
                return cmd.execute(&mut*state.phrases.write().unwrap()).map(|x|x.map(Phrases))
            },
            Editor(cmd) => {
                return cmd.execute(&mut state.editor).map(|x|x.map(Editor))
            },
            Arrangement(cmd) => {
                return cmd.execute(&mut state.arrangement).map(|x|x.map(Arrangement))
            },
        }
        state.show_phrase();
        state.update_status();
        Ok(None)
    }
}
impl<E: Engine> Command<Arrangement<E>> for ArrangementCommand {
    fn execute (self, state: &mut Arrangement<E>) -> Perhaps<Self> {
        use ArrangementCommand::*;
        match self {
            New  => todo!(),
            Load => todo!(),
            Save => todo!(),
            ToggleViewMode => { state.mode.to_next(); },
            Delete         => { state.delete(); },
            Activate       => { state.activate(); },
            Increment      => { state.increment(); },
            Decrement      => { state.decrement(); },
            ZoomIn         => { state.zoom_in(); },
            ZoomOut        => { state.zoom_out(); },
            MoveBack       => { state.move_back(); },
            MoveForward    => { state.move_forward(); },
            RandomColor    => { state.randomize_color(); },
            Put            => { state.phrase_put(); },
            Get            => { state.phrase_get(); },
            AddScene       => { state.scene_add(None, None)?; },
            AddTrack       => { state.track_add(None, None)?; },
            ToggleLoop     => { state.toggle_loop() },
            GoUp           => { state.go_up() },
            GoDown         => { state.go_down() },
            GoLeft         => { state.go_left() },
            GoRight        => { state.go_right() },
        };
        Ok(None)
    }
}
