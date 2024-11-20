use crate::*;

impl Handle<Tui> for TransportTui {
    fn handle (&mut self, from: &TuiInput) -> Perhaps<bool> {
        TransportCommand::execute_with_state(self, from)
    }
}
impl Handle<Tui> for SequencerTui {
    fn handle (&mut self, i: &TuiInput) -> Perhaps<bool> {
        SequencerCommand::execute_with_state(self, i)
    }
}
impl Handle<Tui> for ArrangerTui {
    fn handle (&mut self, i: &TuiInput) -> Perhaps<bool> {
        ArrangerCommand::execute_with_state(self, i)
    }
}
//impl Handle<Tui> for PhrasesModel {
    //fn handle (&mut self, from: &TuiInput) -> Perhaps<bool> {
        //PhrasesCommand::execute_with_state(self, from)
    //}
//}
//impl Handle<Tui> for PhraseEditorModel {
    //fn handle (&mut self, from: &TuiInput) -> Perhaps<bool> {
        //PhraseCommand::execute_with_state(self, from)
    //}
//}
