use crate::*;

pub struct ArrangementEditor<E: Engine> {
    pub state:    Arrangement,
    /// Currently selected element.
    pub selected: ArrangementEditorFocus,
    /// Display mode of arranger
    pub mode:     ArrangementEditorMode,
    /// Background color of arrangement
    pub color:    ItemColor,
    /// Width and height of arrangement area at last render
    pub size:     Measure<E>,
    /// Whether the arranger is currently focused
    pub focused:  bool,
    /// Whether this is currently in edit mode
    pub entered:  bool,
}

/// Display mode of arranger
#[derive(Clone, PartialEq)]
pub enum ArrangementEditorMode {
    /// Tracks are rows
    Horizontal,
    /// Tracks are columns
    Vertical(usize),
}

impl<E: Engine> Audio for ArrangementEditor<E> {
    #[inline] fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        self.state.process(client, scope)
    }
}

impl Content for ArrangementEditor<Tui> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        Layers::new(move |add|{
            match self.mode {
                ArrangementEditorMode::Horizontal =>
                    add(&HorizontalArranger(&self))?,
                ArrangementEditorMode::Vertical(factor) =>
                    add(&VerticalArranger(&self, factor))?
            };
            add(&self.size)
        })
    }
}

impl<E: Engine> ArrangementEditor<E> {
    pub fn new (state: Arrangement) -> Self {
        Self {
            state,
            selected: ArrangementEditorFocus::Clip(0, 0),
            mode:     ArrangementEditorMode::Vertical(2),
            color:    Color::Rgb(28, 35, 25).into(),
            size:     Measure::new(),
            focused:  false,
            entered:  false,
        }
    }
}
