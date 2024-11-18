use crate::*;

pub trait TransportControl: ClockApi {}

impl TransportControl for TransportTui {}

impl TransportControl for SequencerTui {}

impl TransportControl for ArrangerTui {}

pub trait SequencerControl {}

impl SequencerControl for SequencerTui {}

pub trait ArrangerControl {
    fn selected (&self) -> ArrangerSelection;
}

impl ArrangerControl for ArrangerTui {
    fn selected (&self) -> ArrangerSelection {
        self.selected
    }
}

pub trait PhrasesControl {
    fn phrases_mode (&self) -> &Option<PhrasesMode>;
    fn phrases_mode_mut (&mut self) -> &mut Option<PhrasesMode>;
    fn phrase_rename_begin (&mut self) {
        *self.phrases_mode_mut() = Some(PhrasesMode::Rename(
            self.phrase,
            self.phrases[self.phrase].read().unwrap().name.clone()
        ))
    }
    fn phrase_length_begin (&mut self) {
        *self.phrases_mode_mut() = Some(PhrasesMode::Length(
            self.phrase,
            self.phrases[self.phrase].read().unwrap().length,
            PhraseLengthFocus::Bar
        ))
    }
}

impl PhrasesControl for SequencerTui {
    fn phrases_mode (&self) -> &Option<PhrasesMode> {
        &self.phrases_mode
    }
    fn phrases_mode_mut (&mut self) -> &mut Option<PhrasesMode> {
        &mut self.phrases_mode
    }
}

impl PhrasesControl for ArrangerTui {
    fn phrases_mode (&self) -> &Option<PhrasesMode> {
        &self.phrases_mode
    }
    fn phrases_mode_mut (&mut self) -> &mut Option<PhrasesMode> {
        &mut self.phrases_mode
    }
}

impl PhrasesControl for PhrasesTui {
    fn phrases_mode (&self) -> &Option<PhrasesMode> {
        &self.mode
    }
    fn phrases_mode_mut (&mut self) -> &mut Option<PhrasesMode> {
        &mut self.mode
    }
}


pub trait PhraseControl {
    fn phrase_entered (&self) -> bool;
    fn time_axis (&self) -> &RwLock<ScaledAxis<usize>>;
    fn note_axis (&self) -> &RwLock<FixedAxis<usize>>;
    fn note_len (&self) -> usize;
    fn note_len_mut (&mut self) -> &mut usize;
}

impl PhraseControl for SequencerTui {
    fn phrase_entered (&self) -> bool {
        self.entered && self.focused() == SequencerFocus::PhraseEditor
    }
    fn time_axis (&self) -> &RwLock<ScaledAxis<usize>> {
        todo!()
    }
    fn note_axis (&self) -> &RwLock<FixedAxis<usize>> {
        todo!()
    }
    fn note_len (&self) -> usize {
        todo!()
    }
    fn note_len_mut (&mut self) -> &mut usize {
        todo!()
    }
}

impl PhraseControl for ArrangerTui {
    fn phrase_entered (&self) -> bool {
        self.entered && self.focused() == ArrangerFocus::PhraseEditor
    }
    fn time_axis (&self) -> &RwLock<ScaledAxis<usize>> {
        todo!()
    }
    fn note_axis (&self) -> &RwLock<FixedAxis<usize>> {
        todo!()
    }
    fn note_len (&self) -> usize {
        todo!()
    }
    fn note_len_mut (&mut self) -> &mut usize {
        todo!()
    }
}
