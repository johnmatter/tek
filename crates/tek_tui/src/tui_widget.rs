use crate::*;

impl Widget for TransportTui {
    type Engine = Tui;
    fn layout (&self, to: [u16;2]) -> Perhaps<[u16;2]> {
        TransportView::from(self).layout(to)
    }
    fn render (&self, to: &mut TuiOutput) -> Usually<()> {
        TransportView::from(self).render(to)
    }
}

impl Widget for PhrasesModel {
    type Engine = Tui;
    fn layout (&self, to: [u16;2]) -> Perhaps<[u16;2]> {
        PhrasesView(self).layout(to)
    }
    fn render (&self, to: &mut TuiOutput) -> Usually<()> {
        PhrasesView(self).render(to)
    }
}

impl Widget for PhraseEditorModel {
    type Engine = Tui;
    fn layout (&self, to: [u16;2]) -> Perhaps<[u16;2]> {
        PhraseView(self).layout(to)
    }
    fn render (&self, to: &mut TuiOutput) -> Usually<()> {
        PhraseView(self).render(to)
    }
}
