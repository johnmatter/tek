use crate::*;

macro_rules! impl_jack_api {
    ($Struct:ident $(:: $field:ident)*) => {
        impl JackApi for $Struct {
            fn jack (&self) -> &Arc<RwLock<JackClient>> {
                &self$(.$field)*
            }
        }
    }
}

macro_rules! impl_clock_api {
    ($Struct:ident $(:: $field:ident)*) => {
        impl ClockApi for $Struct {
            fn timebase (&self) -> &Arc<Timebase> {
                &self$(.$field)*.current.timebase
            }
            fn quant (&self) -> &Quantize {
                &self$(.$field)*.quant
            }
            fn sync (&self) -> &LaunchSync {
                &self$(.$field)*.sync
            }
        }
    }
}

macro_rules! impl_playhead_api {
    ($Struct:ident $(:: $field:ident)*) => {
        impl PlayheadApi for $Struct {
            fn current (&self) -> &Instant {
                &self$(.$field)*.current
            }
            fn transport (&self) -> &jack::Transport {
                &self$(.$field)*.transport
            }
            fn playing (&self) -> &RwLock<Option<TransportState>> {
                &self$(.$field)*.playing
            }
            fn started (&self) -> &RwLock<Option<(usize, usize)>> {
                &self$(.$field)*.started
            }
        }
    }
}

macro_rules! impl_has_phrases {
    ($Struct:ident $(:: $field:ident)*) => {
        impl HasPhrases for $Struct {
            fn phrases (&self) -> &Vec<Arc<RwLock<Phrase>>> {
                &self$(.$field)*.phrases
            }
            fn phrases_mut (&mut self) -> &mut Vec<Arc<RwLock<Phrase>>> {
                &mut self$(.$field)*.phrases
            }
        }
    }
}

macro_rules! impl_midi_player {
    ($Struct:ident $(:: $field:ident)*) => {
        impl HasPhrase for $Struct {
            fn reset (&self) -> bool {
                self$(.$field)*.reset
            } 
            fn reset_mut (&mut self) -> &mut bool {
                &mut self$(.$field)*.reset
            } 
            fn phrase (&self) -> &Option<(Instant, Option<Arc<RwLock<Phrase>>>)> {
                todo!()
            }
            fn phrase_mut (&self) -> &mut Option<(Instant, Option<Arc<RwLock<Phrase>>>)> {
                todo!()
            }
            fn next_phrase (&self) -> &Option<(Instant, Option<Arc<RwLock<Phrase>>>)> {
                todo!()
            }
            fn next_phrase_mut (&mut self) -> &mut Option<(Instant, Option<Arc<RwLock<Phrase>>>)> {
                todo!()
            }
        }
        impl MidiInputApi for $Struct {
            fn midi_ins(&self) -> &Vec<Port<jack::MidiIn>> {
                todo!()
            }
            fn midi_ins_mut(&self) -> &mut Vec<Port<jack::MidiIn>> {
                todo!()
            }
            fn recording(&self) -> bool {
                todo!()
            }
            fn recording_mut(&mut self) -> &mut bool {
                todo!()
            }
            fn monitoring(&self) -> bool {
                todo!()
            }
            fn monitoring_mut(&mut self) -> &mut bool {
                todo!()
            }
            fn overdub(&self) -> bool {
                todo!()
            }
            fn overdub_mut(&mut self) -> &mut bool {
                todo!()
            }
            fn notes_in(&self) -> &Arc<RwLock<[bool; 128]>> {
                todo!()
            }
        }
        impl MidiOutputApi for $Struct {
            fn midi_outs (&self) -> &Vec<Port<jack::MidiOut>> {
                todo!()
            }
            fn midi_outs_mut (&mut self) -> &mut Vec<Port<jack::MidiOut>> {
                todo!()
            }
            fn midi_note (&mut self) -> &mut Vec<u8> {
                todo!()
            }
            fn notes_out (&self) -> &Arc<RwLock<[bool; 128]>> {
                todo!()
            }
        }
        impl MidiPlayerApi for $Struct {}
    }
}

macro_rules! impl_phrases_control {
    ($Struct:ident $(:: $field:ident)*) => {
        impl PhrasesControl for $Struct {
            fn phrase_index (&self) -> usize {
                self.phrases.phrase.load(Ordering::Relaxed)
            }
            fn set_phrase_index (&self, value: usize) {
                self.phrases.phrase.store(value, Ordering::Relaxed);
            }
            fn phrases_mode (&self) -> &Option<PhrasesMode> {
                &self.phrases.mode
            }
            fn phrases_mode_mut (&mut self) -> &mut Option<PhrasesMode> {
                &mut self.phrases.mode
            }
        }
    }
}

macro_rules! impl_phrase_editor_control {
    ($Struct:ident $(:: $field:ident)* [$Focus:expr]) => {
        impl PhraseEditorControl for $Struct {
            fn edit_phrase (&self, phrase: &Option<Arc<RwLock<Phrase>>>) {
                //self.editor.show(self.selected_phrase().as_ref());
                //state.editor.phrase = phrase.clone();
                //state.focus(ArrangerFocus::PhraseEditor);
                //state.focus_enter();
                todo!()
            }
            fn editing_phrase (&self) -> &Option<Arc<RwLock<Phrase>>> {
                todo!()
            }
            fn phrase_editor_entered (&self) -> bool {
                self.entered && self.focused() == $Focus
            }
            fn time_axis (&self) -> &RwLock<ScaledAxis<usize>> {
                &self.editor.time_axis
            }
            fn note_axis (&self) -> &RwLock<FixedAxis<usize>> {
                &self.editor.note_axis
            }
            fn note_len (&self) -> usize {
                self.editor.note_len
            }
            fn note_len_mut (&mut self) -> &mut usize {
                &mut self.editor.note_len
            }
            fn put_note (&mut self) {
                todo!()
            }
        }
    }
}

impl_jack_api!(TransportTui::jack);
impl_jack_api!(SequencerTui::jack);
impl_jack_api!(ArrangerTui::jack);
impl_clock_api!(TransportTui::state);
impl_clock_api!(SequencerTui::transport);
impl_clock_api!(ArrangerTui::transport);
impl_clock_api!(PhrasePlayerModel::transport);
impl_clock_api!(ArrangerTrack);
impl_playhead_api!(TransportTui::state);
impl_playhead_api!(SequencerTui::transport);
impl_playhead_api!(ArrangerTui::transport);
impl_playhead_api!(PhrasePlayerModel::transport);
impl_playhead_api!(ArrangerTrack);
impl_has_phrases!(PhrasesModel::phrases);
impl_has_phrases!(SequencerTui::phrases);
impl_has_phrases!(ArrangerTui::phrases);
impl_midi_player!(SequencerTui::player);
impl_midi_player!(ArrangerTrack::player);
impl_midi_player!(PhrasePlayerModel);
impl_phrases_control!(SequencerTui);
impl_phrases_control!(ArrangerTui);
impl_phrase_editor_control!(SequencerTui [SequencerFocus::PhraseEditor]);
impl_phrase_editor_control!(ArrangerTui [ArrangerFocus::PhraseEditor]);
