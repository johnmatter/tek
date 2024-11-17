use crate::*;

impl HasPhrases for ArrangerTui {
    fn phrases (&self) -> &Vec<Arc<RwLock<Phrase>>> {
        &self.phrases
    }
    fn phrases_mut (&mut self) -> &mut Vec<Arc<RwLock<Phrase>>> {
        &mut self.phrases
    }
}

impl HasPhrases for SequencerTui {
    fn phrases (&self) -> &Vec<Arc<RwLock<Phrase>>> {
        &self.phrases
    }
    fn phrases_mut (&mut self) -> &mut Vec<Arc<RwLock<Phrase>>> {
        &mut self.phrases
    }
}

impl HasPhrases for PhrasesTui {
    fn phrases (&self) -> &Vec<Arc<RwLock<Phrase>>> {
        &self.phrases
    }
    fn phrases_mut (&mut self) -> &mut Vec<Arc<RwLock<Phrase>>> {
        &mut self.phrases
    }
}

impl HasPhrase for SequencerTui {
    fn reset (&self) -> bool {
        self.reset
    } 
    fn reset_mut (&mut self) -> &mut bool {
        &mut self.reset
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

impl ArrangerSceneApi for ArrangerScene {
    fn name (&self) -> &Arc<RwLock<String>> {
        &self.name
    }
    fn clips (&self) -> &Vec<Option<Arc<RwLock<Phrase>>>> {
        &self.clips
    }
    fn color (&self) -> ItemColor {
        self.color
    }
}

impl HasScenes<ArrangerScene> for ArrangerTui {
    fn scenes (&self) -> &Vec<ArrangerScene> {
        &self.scenes
    }
    fn scenes_mut (&mut self) -> &mut Vec<ArrangerScene> {
        &mut self.scenes
    }
    fn scene_add (&mut self, name: Option<&str>, color: Option<ItemColor>)
        -> Usually<&mut ArrangerScene>
    {
        let name = name.map_or_else(||self.scene_default_name(), |x|x.to_string());
        let scene = ArrangerScene {
            name:  Arc::new(name.into()),
            clips: vec![None;self.tracks().len()],
            color: color.unwrap_or_else(||ItemColor::random()),
        };
        self.scenes_mut().push(scene);
        let index = self.scenes().len() - 1;
        Ok(&mut self.scenes_mut()[index])
    }
}

impl HasTracks<ArrangerTrack> for ArrangerTui {
    fn tracks (&self) -> &Vec<ArrangerTrack> {
        &self.tracks
    }
    fn tracks_mut (&mut self) -> &mut Vec<ArrangerTrack> {
        &mut self.tracks
    }
}

impl ArrangerTracksApi<ArrangerTrack> for ArrangerTui {
    fn track_add (&mut self, name: Option<&str>, color: Option<ItemColor>)
        -> Usually<&mut ArrangerTrack>
    {
        let name = name.map_or_else(||self.track_default_name(), |x|x.to_string());
        let track = ArrangerTrack {
            width:       name.len() + 2,
            name:        Arc::new(name.into()),
            color:       color.unwrap_or_else(||ItemColor::random()),
            midi_ins:    vec![],
            midi_outs:   vec![],
            reset:       true,
            recording:   false,
            monitoring:  false,
            overdub:     false,
            play_phrase: None,
            next_phrase: None,
            notes_in:    RwLock::new([false;128]).into(),
            notes_out:   RwLock::new([false;128]).into(),
        };
        self.tracks_mut().push(track);
        let index = self.tracks().len() - 1;
        Ok(&mut self.tracks_mut()[index])
    }
    fn track_del (&mut self, index: usize) {
        self.tracks_mut().remove(index);
        for scene in self.scenes_mut().iter_mut() {
            scene.clips.remove(index);
        }
    }
}

impl ArrangerTrackApi for ArrangerTrack {
    /// Name of track
    fn name (&self) -> &Arc<RwLock<String>> {
        &self.name
    }
    /// Preferred width of track column
    fn width (&self) -> usize {
        self.width
    }
    /// Preferred width of track column
    fn width_mut (&mut self) -> &mut usize {
        &mut self.width
    }
    /// Identifying color of track
    fn color (&self) -> ItemColor {
        self.color
    }
}

impl HasPhrase for ArrangerTrack {
    fn reset (&self) -> bool {
        self.reset
    } 
    fn reset_mut (&mut self) -> &mut bool {
        &mut self.reset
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

impl MidiInputApi for ArrangerTrack {
    fn midi_ins (&self) -> &Vec<Port<jack::MidiIn>> {
        todo!()
    }
    fn midi_ins_mut (&self) -> &mut Vec<Port<jack::MidiIn>> {
        todo!()
    }
    fn recording (&self) -> bool {
        todo!()
    }
    fn recording_mut (&mut self) -> &mut bool {
        todo!()
    }
    fn monitoring (&self) -> bool {
        todo!()
    }
    fn monitoring_mut (&mut self) -> &mut bool {
        todo!()
    }
    fn overdub (&self) -> bool {
        todo!()
    }
    fn overdub_mut (&mut self) -> &mut bool {
        todo!()
    }
    fn notes_in (&self) -> &Arc<RwLock<[bool; 128]>> {
        todo!()
    }
}

impl MidiOutputApi for ArrangerTrack {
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

impl ClockApi for ArrangerTrack {
    fn timebase (&self) -> &Arc<Timebase> {
        todo!()
    }
    fn quant (&self) -> &Quantize {
        todo!()
    }
    fn sync (&self) -> &LaunchSync {
        todo!()
    }
}

impl PlayheadApi for ArrangerTrack {
    fn current (&self) -> &Instant {
        todo!()
    }
    fn transport (&self) -> &Transport {
        todo!()
    }
    fn playing (&self) -> &RwLock<Option<TransportState>> {
        todo!()
    }
    fn started (&self) -> &RwLock<Option<(usize, usize)>> {
        todo!()
    }
}

impl PlayerApi for ArrangerTrack {}


/// General methods for arranger
impl ArrangerTui {
    pub fn selected_scene (&self) -> Option<&ArrangerScene> {
        self.selected.scene().map(|s|self.scenes().get(s)).flatten()
    }
    pub fn selected_scene_mut (&mut self) -> Option<&mut ArrangerScene> {
        self.selected.scene().map(|s|self.scenes_mut().get_mut(s)).flatten()
    }
    pub fn selected_phrase (&self) -> Option<Arc<RwLock<Phrase>>> {
        self.selected_scene()?.clips.get(self.selected.track()?)?.clone()
    }

    /// Focus the editor with the current phrase
    pub fn show_phrase (&mut self) {
        self.editor.show(self.selected_phrase().as_ref());
    }

    pub fn activate (&mut self) {
        let scenes = self.scenes();
        let tracks = self.tracks_mut();
        match self.selected {
            ArrangerSelection::Scene(s) => {
                for (t, track) in tracks.iter_mut().enumerate() {
                    let player = &mut track.player;
                    let clip = scenes[s].clips[t].as_ref();
                    if player.phrase.is_some() || clip.is_some() {
                        player.enqueue_next(clip);
                    }
                }
                // TODO make transport available here, so that
                // activating a scene when stopped starts playback
                //if self.is_stopped() {
                    //self.transport.toggle_play()
                //}
            },
            ArrangerSelection::Clip(t, s) => {
                tracks[t].player.enqueue_next(scenes[s].clips[t]);
            },
            _ => {}
        }
    }

    pub fn is_first_row (&self) -> bool {
        let selected = self.selected;
        selected.is_mix() || selected.is_track()
    }

    pub fn is_last_row (&self) -> bool {
        let selected = self.selected;
        (self.scenes().len() == 0 && (selected.is_mix() || selected.is_track())) || match selected {
            ArrangerSelection::Scene(s)   => s == self.scenes().len() - 1,
            ArrangerSelection::Clip(_, s) => s == self.scenes().len() - 1,
            _ => false
        }
    }

    pub fn toggle_loop (&mut self) {
        if let Some(phrase) = self.selected_phrase() {
            phrase.write().unwrap().toggle_loop()
        }
    }

    pub fn randomize_color (&mut self) {
        match self.selected {
            ArrangerSelection::Mix        => {
                self.color = ItemColor::random_dark()
            },
            ArrangerSelection::Track(t)   => {
                self.tracks_mut()[t].color = ItemColor::random()
            },
            ArrangerSelection::Scene(s)   => {
                self.scenes_mut()[s].color = ItemColor::random()
            },
            ArrangerSelection::Clip(t, s) => {
                if let Some(phrase) = &self.scenes_mut()[s].clips[t] {
                    phrase.write().unwrap().color = ItemColorTriplet::random();
                }
            }
        }
    }
}

impl PhrasesTui {
    pub fn new (phrases: Vec<Arc<RwLock<Phrase>>>) -> Self {
        Self {
            scroll:  0,
            phrase:  0,
            mode:    None,
            focused: false,
            entered: false,
            phrases,
        }
    }
    pub fn len (&self) -> usize {
        self.phrases.len()
    }
    pub fn phrase (&self) -> &Arc<RwLock<Phrase>> {
        &self.phrases[self.phrase]
    }
    pub fn index_before (&self, index: usize) -> usize {
        index.overflowing_sub(1).0.min(self.len() - 1)
    }
    pub fn index_after (&self, index: usize) -> usize {
        (index + 1) % self.len()
    }
    pub fn index_of (&self, phrase: &Phrase) -> Option<usize> {
        for i in 0..self.phrases.len() {
            if *self.phrases[i].read().unwrap() == *phrase { return Some(i) }
        }
        return None
    }
    fn new_phrase (name: Option<&str>, color: Option<ItemColorTriplet>) -> Arc<RwLock<Phrase>> {
        Arc::new(RwLock::new(Phrase::new(
            String::from(name.unwrap_or("(new)")), true, 4 * PPQ, None, color
        )))
    }
    pub fn delete_selected (&mut self) {
        if self.phrase > 0 {
            self.phrases.remove(self.phrase);
            self.phrase = self.phrase.min(self.phrases.len().saturating_sub(1));
        }
    }
    pub fn append_new (&mut self, name: Option<&str>, color: Option<ItemColorTriplet>) {
        self.phrases.push(Self::new_phrase(name, color));
        self.phrase = self.phrases.len() - 1;
    }
    pub fn insert_new (&mut self, name: Option<&str>, color: Option<ItemColorTriplet>) {
        self.phrases.insert(self.phrase + 1, Self::new_phrase(name, color));
        self.phrase += 1;
    }
    pub fn insert_dup (&mut self) {
        let mut phrase = self.phrases[self.phrase].read().unwrap().duplicate();
        phrase.color = ItemColorTriplet::random_near(phrase.color, 0.25);
        self.phrases.insert(self.phrase + 1, Arc::new(RwLock::new(phrase)));
        self.phrase += 1;
    }
    pub fn move_up (&mut self) {
        if self.phrase > 1 {
            self.phrases.swap(self.phrase - 1, self.phrase);
            self.phrase -= 1;
        }
    }
    pub fn move_down (&mut self) {
        if self.phrase < self.phrases.len().saturating_sub(1) {
            self.phrases.swap(self.phrase + 1, self.phrase);
            self.phrase += 1;
        }
    }
}









    //pub fn track_next (&mut self, last_track: usize) {
        //use ArrangerSelection::*;
        //*self = match self {
            //Mix        => Track(0),
            //Track(t)   => Track(last_track.min(*t + 1)),
            //Scene(s)   => Clip(0, *s),
            //Clip(t, s) => Clip(last_track.min(*t + 1), *s),
        //}
    //}
    //pub fn track_prev (&mut self) {
        //use ArrangerSelection::*;
        //*self = match self {
            //Mix        => Mix,
            //Scene(s)   => Scene(*s),
            //Track(t)   => if *t == 0 { Mix } else { Track(*t - 1) },
            //Clip(t, s) => if *t == 0 { Scene(*s) } else { Clip(t.saturating_sub(1), *s) }
        //}
    //}
    //pub fn scene_next (&mut self, last_scene: usize) {
        //use ArrangerSelection::*;
        //*self = match self {
            //Mix        => Scene(0),
            //Track(t)   => Clip(*t, 0),
            //Scene(s)   => Scene(last_scene.min(*s + 1)),
            //Clip(t, s) => Clip(*t, last_scene.min(*s + 1)),
        //}
    //}
    //pub fn scene_prev (&mut self) {
        //use ArrangerSelection::*;
        //*self = match self {
            //Mix        => Mix,
            //Track(t)   => Track(*t),
            //Scene(s)   => if *s == 0 { Mix } else { Scene(*s - 1) },
            //Clip(t, s) => if *s == 0 { Track(*t) } else { Clip(*t, s.saturating_sub(1)) }
        //}
    //}

//pub fn arranger_menu_bar () -> MenuBar {
    //use ArrangerCommand as Cmd;
    //use ArrangerCommand       as Edit;
    //use ArrangerSelection   as Focus;
    //use ArrangerTrackCommand  as Track;
    //use ArrangerClipCommand   as Clip;
    //use ArrangerSceneCommand  as Scene;
    //use TransportCommand         as Transport;
    //MenuBar::new()
        //.add({
            //use ArrangerCommand::*;
            //Menu::new("File")
                //.cmd("n", "New project",       ArrangerViewCommand::Arranger(New))
                //.cmd("l", "Load project",      ArrangerViewCommand::Arranger(Load))
                //.cmd("s", "Save project",      ArrangerViewCommand::Arranger(Save))
        //})
        //.add({
            //Menu::new("Transport")
                //.cmd("p", "Play",              TransportCommand::Transport(Play(None)))
                //.cmd("P", "Play from start",   TransportCommand::Transport(Play(Some(0))))
                //.cmd("s", "Pause",             TransportCommand::Transport(Stop(None)))
                //.cmd("S", "Stop and rewind",   TransportCommand::Transport(Stop(Some(0))))
        //})
        //.add({
            //use ArrangerCommand::*;
            //Menu::new("Track")
                //.cmd("a", "Append new",        ArrangerViewCommand::Arranger(AddTrack))
                //.cmd("i", "Insert new",        ArrangerViewCommand::Arranger(AddTrack))
                //.cmd("n", "Rename",            ArrangerViewCommand::Arranger(AddTrack))
                //.cmd("d", "Delete",            ArrangerViewCommand::Arranger(AddTrack))
                //.cmd(">", "Move up",           ArrangerViewCommand::Arranger(AddTrack))
                //.cmd("<", "Move down",         ArrangerViewCommand::Arranger(AddTrack))
        //})
        //.add({
            //use ArrangerCommand::*;
            //Menu::new("Scene")
                //.cmd("a", "Append new",        ArrangerViewCommand::Arranger(AddScene))
                //.cmd("i", "Insert new",        ArrangerViewCommand::Arranger(AddTrack))
                //.cmd("n", "Rename",            ArrangerViewCommand::Arranger(AddTrack))
                //.cmd("d", "Delete",            ArrangerViewCommand::Arranger(AddTrack))
                //.cmd(">", "Move up",           ArrangerViewCommand::Arranger(AddTrack))
                //.cmd("<", "Move down",         ArrangerViewCommand::Arranger(AddTrack))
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

    //pub fn phrase_next (&mut self) {
        //if let ArrangerSelection::Clip(track, scene) = self.selected {
            //if let Some(ref mut phrase) = self.model.scenes[scene].clips[track] {
                //let phrases = self.model.phrases.read().unwrap();
                //let index = phrases.index_of(&*phrase.read().unwrap());
                //if let Some(index) = index {
                    //if index < phrases.len().saturating_sub(1) {
                        //*phrase = phrases[index + 1].clone();
                    //}
                //}
            //}
        //}
    //}
    //pub fn phrase_prev (&mut self) {
        //if let ArrangerSelection::Clip(track, scene) = self.selected {
            //if let Some(ref mut phrase) = self.model.scenes[scene].clips[track] {
                //let phrases = self.model.phrases.read().unwrap();
                //let index = phrases.index_of(&*phrase.read().unwrap());
                //if let Some(index) = index {
                    //if index > 0 {
                        //*phrase = phrases[index - 1].clone();
                    //}
                //}
            //}
        //}
    //}
    
    //pub fn phrase_get (&mut self) {
        //if let ArrangerSelection::Clip(track, scene) = self.selected {
            //if let Some(phrase) = &self.model.scenes[scene].clips[track] {
                //let mut phrases = self.model.phrases.write().unwrap();
                //if let Some(index) = &*phrases.index_of(&*phrase.read().unwrap()) {
                    //self.model.phrase = index;
                //}
            //}
        //}
    //}

    ///// Focus the editor with the current phrase
    //pub fn edit_phrase (&mut self) {
        //if self.arrangement.selected.is_clip() && self.arrangement.phrase().is_none() {
            //self.phrases.append_new(None, Some(self.next_color().into()));
            //self.arrangement.phrase_put();
        //}
        //self.show_phrase();
        //self.focus(ArrangerFocus::PhraseEditor);
        //self.editor.entered = true;
    //}

    //pub fn next_color (&self) -> ItemColor {
        //if let ArrangerSelection::Clip(track, scene) = self.arrangement.selected {
            //let track_color = self.arrangement.model.tracks[track].color;
            //let scene_color = self.arrangement.model.scenes[scene].color;
            //track_color.mix(scene_color, 0.5).mix(ItemColor::random(), 0.25)
        //} else {
            //panic!("could not compute next color")
        //}
    //}
    //pub fn phrase_del (&mut self) {
        //let track_index = self.selected.track();
        //let scene_index = self.selected.scene();
        //track_index
            //.and_then(|index|self.model.tracks.get_mut(index).map(|track|(index, track)))
            //.map(|(track_index, _)|scene_index
                //.and_then(|index|self.model.scenes.get_mut(index))
                //.map(|scene|scene.clips[track_index] = None));
    //}
    //pub fn phrase_put (&mut self) {
        //if let ArrangerSelection::Clip(track, scene) = self.selected {
            //self.model.scenes[scene].clips[track] = self.selected_phrase().clone();
        //}
    //}
    //pub fn selected_scene (&self) -> Option<&ArrangerScene> {
        //self.selected.scene().map(|s|self.model.scenes.get(s)).flatten()
    //}
    //pub fn selected_scene_mut (&mut self) -> Option<&mut ArrangerScene> {
        //self.selected.scene().map(|s|self.model.scenes.get_mut(s)).flatten()
    //}
    //pub fn selected_phrase (&self) -> Option<Arc<RwLock<Phrase>>> {
        //self.selected_scene()?.clips.get(self.selected.track()?)?.clone()
    //}

impl PhraseTui {
    pub fn new () -> Self {
        Self {
            phrase:    None,
            note_len:  24,
            notes_in:  Arc::new(RwLock::new([false;128])),
            notes_out: Arc::new(RwLock::new([false;128])),
            keys:      keys_vert(),
            buffer:    Default::default(),
            focused:   false,
            entered:   false,
            mode:      false,
            now:       Arc::new(0.into()),
            width:     0.into(),
            height:    0.into(),
            note_axis: RwLock::new(FixedAxis  {
                start: 12,
                point: Some(36),
                clamp: Some(127)
            }),
            time_axis: RwLock::new(ScaledAxis {
                start: 00,
                point: Some(00),
                clamp: Some(000),
                scale: 24
            }),
        }
    }

    pub fn time_cursor_advance (&self) {
        let point   = self.time_axis.read().unwrap().point;
        let length  = self.phrase.as_ref().map(|p|p.read().unwrap().length).unwrap_or(1);
        let forward = |time|(time + self.note_len) % length;
        self.time_axis.write().unwrap().point = point.map(forward);
    }

    pub fn put (&mut self) {
        if let (Some(phrase), Some(time), Some(note)) = (
            &self.phrase,
            self.time_axis.read().unwrap().point,
            self.note_axis.read().unwrap().point,
        ) {
            let mut phrase = phrase.write().unwrap();
            let key: u7 = u7::from((127 - note) as u8);
            let vel: u7 = 100.into();
            let start = time;
            let end   = (start + self.note_len) % phrase.length;
            phrase.notes[time].push(MidiMessage::NoteOn { key, vel });
            phrase.notes[end].push(MidiMessage::NoteOff { key, vel });
            self.buffer = Self::redraw(&phrase);
        }
    }
    /// Select which pattern to display. This pre-renders it to the buffer at full resolution.
    pub fn show (&mut self, phrase: Option<&Arc<RwLock<Phrase>>>) {
        if let Some(phrase) = phrase {
            self.phrase = Some(phrase.clone());
            self.time_axis.write().unwrap().clamp = Some(phrase.read().unwrap().length);
            self.buffer = Self::redraw(&*phrase.read().unwrap());
        } else {
            self.phrase = None;
            self.time_axis.write().unwrap().clamp = Some(0);
            self.buffer = Default::default();
        }
    }
    fn redraw (phrase: &Phrase) -> BigBuffer {
        let mut buf = BigBuffer::new(usize::MAX.min(phrase.length), 65);
        Self::fill_seq_bg(&mut buf, phrase.length, phrase.ppq);
        Self::fill_seq_fg(&mut buf, &phrase);
        buf
    }
    fn fill_seq_bg (buf: &mut BigBuffer, length: usize, ppq: usize) {
        for x in 0..buf.width {
            // Only fill as far as phrase length
            if x as usize >= length { break }
            // Fill each row with background characters
            for y in 0 .. buf.height {
                buf.get_mut(x, y).map(|cell|{
                    cell.set_char(if ppq == 0 {
                        '·'
                    } else if x % (4 * ppq) == 0 {
                        '│'
                    } else if x % ppq == 0 {
                        '╎'
                    } else {
                        '·'
                    });
                    cell.set_fg(Color::Rgb(48, 64, 56));
                    cell.modifier = Modifier::DIM;
                });
            }
        }
    }
    fn fill_seq_fg (buf: &mut BigBuffer, phrase: &Phrase) {
        let mut notes_on = [false;128];
        for x in 0..buf.width {
            if x as usize >= phrase.length {
                break
            }
            if let Some(notes) = phrase.notes.get(x as usize) {
                if phrase.percussive {
                    for note in notes {
                        match note {
                            MidiMessage::NoteOn { key, .. } =>
                                notes_on[key.as_int() as usize] = true,
                            _ => {}
                        }
                    }
                } else {
                    for note in notes {
                        match note {
                            MidiMessage::NoteOn { key, .. } =>
                                notes_on[key.as_int() as usize] = true,
                            MidiMessage::NoteOff { key, .. } =>
                                notes_on[key.as_int() as usize] = false,
                            _ => {}
                        }
                    }
                }
                for y in 0..buf.height {
                    if y >= 64 {
                        break
                    }
                    if let Some(block) = half_block(
                        notes_on[y as usize * 2],
                        notes_on[y as usize * 2 + 1],
                    ) {
                        buf.get_mut(x, y).map(|cell|{
                            cell.set_char(block);
                            cell.set_fg(Color::White);
                        });
                    }
                }
                if phrase.percussive {
                    notes_on.fill(false);
                }
            }
        }
    }
}
