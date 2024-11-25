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
            fn quant (&self) -> &Arc<Quantize> {
                &self$(.$field)*.quant
            }
            fn sync (&self) -> &Arc<LaunchSync> {
                &self$(.$field)*.sync
            }
            fn current (&self) -> &Arc<Instant> {
                &self$(.$field)*.current
            }
            fn transport_handle (&self) -> &Arc<Transport> {
                &self$(.$field)*.transport
            }
            fn transport_state  (&self) -> &Arc<RwLock<Option<TransportState>>> {
                &self$(.$field)*.playing
            }
            fn transport_offset (&self) -> &Arc<RwLock<Option<(usize, usize)>>> {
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
            fn play_phrase (&self) -> &Option<(Instant, Option<Arc<RwLock<Phrase>>>)> {
                &self$(.$field)*.play_phrase
            }
            fn play_phrase_mut (&mut self) -> &mut Option<(Instant, Option<Arc<RwLock<Phrase>>>)> {
                &mut self$(.$field)*.play_phrase
            }
            fn next_phrase (&self) -> &Option<(Instant, Option<Arc<RwLock<Phrase>>>)> {
                &self$(.$field)*.next_phrase
            }
            fn next_phrase_mut (&mut self) -> &mut Option<(Instant, Option<Arc<RwLock<Phrase>>>)> {
                &mut self$(.$field)*.next_phrase
            }
        }
        impl MidiInputApi for $Struct {
            fn midi_ins (&self) -> &Vec<Port<jack::MidiIn>> {
                &self$(.$field)*.midi_ins
            }
            fn midi_ins_mut (&mut self) -> &mut Vec<Port<jack::MidiIn>> {
                &mut self$(.$field)*.midi_ins
            }
            fn recording (&self) -> bool {
                self$(.$field)*.recording
            }
            fn recording_mut (&mut self) -> &mut bool {
                &mut self$(.$field)*.recording
            }
            fn monitoring (&self) -> bool {
                self$(.$field)*.monitoring
            }
            fn monitoring_mut (&mut self) -> &mut bool {
                &mut self$(.$field)*.monitoring
            }
            fn overdub (&self) -> bool {
                self$(.$field)*.overdub
            }
            fn overdub_mut (&mut self) -> &mut bool {
                &mut self$(.$field)*.overdub
            }
            fn notes_in (&self) -> &Arc<RwLock<[bool; 128]>> {
                &self$(.$field)*.notes_in
            }
        }
        impl MidiOutputApi for $Struct {
            fn midi_outs (&self) -> &Vec<Port<jack::MidiOut>> {
                &self$(.$field)*.midi_outs
            }
            fn midi_outs_mut (&mut self) -> &mut Vec<Port<jack::MidiOut>> {
                &mut self$(.$field)*.midi_outs
            }
            fn midi_note (&mut self) -> &mut Vec<u8> {
                &mut self$(.$field)*.note_buf
            }
            fn notes_out (&self) -> &Arc<RwLock<[bool; 128]>> {
                &self$(.$field)*.notes_in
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
    (
        $Struct:ident $(:: $field:ident)*
        [$Focus:expr]
        [$self1:ident: $phrase_to_edit:expr]
        [$self2:ident, $phrase:ident: $edit_phrase:expr]
    ) => {
        impl PhraseEditorControl for $Struct {
            fn phrase_to_edit (&$self1) -> Option<Arc<RwLock<Phrase>>> {
                $phrase_to_edit
            }
            fn edit_phrase (&mut $self2, $phrase: Option<Arc<RwLock<Phrase>>>) {
                $edit_phrase
                //self.editor.show(self.selected_phrase().as_ref());
                //state.editor.phrase = phrase.clone();
                //state.focus(ArrangerFocus::PhraseEditor);
                //state.focus_enter();
                //todo!("edit_phrase")
            }
            fn phrase_editing (&self) -> &Option<Arc<RwLock<Phrase>>> {
                todo!("phrase_editing")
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
                todo!("put_note")
            }
        }
    }
}
macro_rules! impl_phrases_view_state {
    ($Struct:ident $(:: $field:ident)* [$self1:ident: $focus:expr] [$self2:ident: $enter:expr]) => {
        impl PhrasesViewState for $Struct {
            fn phrases_focused (&$self1) -> bool {
                $focus
            }
            fn phrases_entered (&$self2) -> bool {
                $enter
            }
            fn phrases (&self) -> &Vec<Arc<RwLock<Phrase>>> {
                &self$(.$field)*.phrases
            }
            fn phrase_index (&self) -> usize {
                self$(.$field)*.phrase.load(Ordering::Relaxed)
            }
            fn phrases_mode (&self) -> &Option<PhrasesMode> {
                &self$(.$field)*.mode
            }
        }
    }
}
macro_rules! impl_phrase_view_state {
    ($Struct:ident $(:: $field:ident)* [$self1:ident : $focused:expr] [$self2:ident : $entered:expr]) => {
        impl PhraseViewState for $Struct {
            fn phrase_editing (&self) -> &Option<Arc<RwLock<Phrase>>> {
                &self$(.$field)*.phrase
            }
            fn phrase_editor_focused (&$self1) -> bool {
                $focused
                //self$(.$field)*.focus.is_focused()
            }
            fn phrase_editor_entered (&$self2) -> bool {
                $entered
                //self$(.$field)*.focus.is_entered()
            }
            fn phrase_editor_size (&self) -> &Measure<Tui> {
                todo!()
            }
            fn keys (&self) -> &Buffer {
                &self$(.$field)*.keys
            }
            fn buffer (&self) -> &BigBuffer {
                &self$(.$field)*.buffer
            }
            fn note_len (&self) -> usize {
                self$(.$field)*.note_len
            }
            fn note_axis (&self) -> &RwLock<FixedAxis<usize>> {
                &self$(.$field)*.note_axis
            }
            fn time_axis (&self) -> &RwLock<ScaledAxis<usize>> {
                &self$(.$field)*.time_axis
            }
            fn now (&self) -> &Arc<Pulse> {
                &self$(.$field)*.now
            }
            fn size (&self) -> &Measure<Tui> {
                &self$(.$field)*.size
            }
        }
    }
}

impl_jack_api!(TransportTui::jack);
impl_jack_api!(SequencerTui::jack);
impl_jack_api!(ArrangerTui::jack);

impl_clock_api!(TransportTui::clock);
impl_clock_api!(SequencerTui::clock);
impl_clock_api!(ArrangerTui::clock);
impl_clock_api!(PhrasePlayerModel::clock);
impl_clock_api!(ArrangerTrack::player::clock);

impl_has_phrases!(PhrasesModel);
impl_has_phrases!(SequencerTui::phrases);
impl_has_phrases!(ArrangerTui::phrases);

impl_midi_player!(SequencerTui::player);
impl_midi_player!(ArrangerTrack::player);
impl_midi_player!(PhrasePlayerModel);

impl_phrases_control!(SequencerTui);
impl_phrases_control!(ArrangerTui);

impl_phrase_editor_control!(SequencerTui
    [AppFocus::Content(SequencerFocus::PhraseEditor)]
    [self: Some(self.phrases.phrases[self.phrases.phrase.load(Ordering::Relaxed)].clone())]
    [self, phrase: self.editor.show(phrase)]
);
impl_phrase_editor_control!(ArrangerTui
    [AppFocus::Content(ArrangerFocus::PhraseEditor)]
    [self: todo!()]
    [self, phrase: todo!()]
);

impl_phrases_view_state!(PhrasesModel
    [self: false]
    [self: false]
);
impl_phrases_view_state!(SequencerTui::phrases
    [self: self.focused() == AppFocus::Content(SequencerFocus::Phrases)]
    [self: self.focused() == AppFocus::Content(SequencerFocus::Phrases)]
);
impl_phrases_view_state!(ArrangerTui::phrases
    [self: self.focused() == AppFocus::Content(ArrangerFocus::Phrases)]
    [self: self.focused() == AppFocus::Content(ArrangerFocus::Phrases)]
);
impl_phrase_view_state!(PhraseEditorModel
    [self: true]
    [self: true]
);
impl_phrase_view_state!(SequencerTui::editor
    [self: self.focused() == AppFocus::Content(SequencerFocus::PhraseEditor)]
    [self: self.entered() && self.focused() == AppFocus::Content(SequencerFocus::PhraseEditor)]
);
impl_phrase_view_state!(ArrangerTui::editor
    [self: self.focused() == AppFocus::Content(ArrangerFocus::PhraseEditor)]
    [self: self.entered() && self.focused() == AppFocus::Content(ArrangerFocus::PhraseEditor)])
;
