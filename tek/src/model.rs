use crate::*;
#[derive(Default)] pub struct App {
    pub jack:       Arc<RwLock<JackConnection>>,
    pub edn:        String,
    pub clock:      Clock,
    pub color:      ItemPalette,
    pub editing:    AtomicBool,
    pub pool:       Option<PoolModel>,
    pub editor:     Option<MidiEditor>,
    pub player:     Option<MidiPlayer>,
    pub sampler:    Option<Sampler>,
    pub midi_buf:   Vec<Vec<Vec<u8>>>,
    pub midi_ins:   Vec<JackPort<MidiIn>>,
    pub midi_outs:  Vec<JackPort<MidiOut>>,
    pub audio_ins:  Vec<JackPort<AudioIn>>,
    pub audio_outs: Vec<JackPort<AudioOut>>,
    pub note_buf:   Vec<u8>,
    pub tracks:     Vec<ArrangerTrack>,
    pub scenes:     Vec<ArrangerScene>,
    pub selected:   ArrangerSelection,
    pub splits:     Vec<u16>,
    pub size:       Measure<TuiOut>,
    pub perf:       PerfModel,
    pub compact:    bool,
}
impl App {
    pub fn sequencer (
        jack:       &Arc<RwLock<JackConnection>>,
        pool:       PoolModel,
        editor:     MidiEditor,
        player:     Option<MidiPlayer>,
        midi_froms: &[PortConnection],
        midi_tos:   &[PortConnection],
    ) -> Self {
        Self {
            edn:      include_str!("../edn/sequencer-view.edn").to_string(),
            jack:     jack.clone(),
            pool:     Some(pool),
            editor:   Some(editor),
            player:   player,
            editing:  false.into(),
            midi_buf: vec![vec![];65536],
            color:    ItemPalette::random(),
            ..Default::default()
        }
    }
    pub fn groovebox (
        jack:        &Arc<RwLock<JackConnection>>,
        pool:        PoolModel,
        editor:      MidiEditor,
        player:      Option<MidiPlayer>,
        midi_froms:  &[PortConnection],
        midi_tos:    &[PortConnection],
        sampler:     Sampler,
        audio_froms: &[&[PortConnection]],
        audio_tos:   &[&[PortConnection]],
    ) -> Self {
        Self {
            edn:     include_str!("../edn/groovebox-view.edn").to_string(),
            sampler: Some(sampler),
            ..Self::sequencer(
                jack, pool, editor,
                player, midi_froms, midi_tos
            )
        }
    }
    pub fn arranger (
        jack:        &Arc<RwLock<JackConnection>>,
        pool:        PoolModel,
        editor:      MidiEditor,
        midi_froms:  &[PortConnection],
        midi_tos:    &[PortConnection],
        sampler:     Sampler,
        audio_froms: &[&[PortConnection]],
        audio_tos:   &[&[PortConnection]],
        scenes:      usize,
        tracks:      usize,
        track_width: usize,
    ) -> Self {
        let mut arranger = Self {
            edn: include_str!("../edn/arranger-view.edn").to_string(),
            ..Self::groovebox(
                jack, pool, editor,
                None, midi_froms, midi_tos,
                sampler, audio_froms, audio_tos
            )
        };
        arranger.scenes_add(scenes);
        arranger.tracks_add(tracks, track_width, &[], &[]);
        arranger
    }
}
has_size!(<TuiOut>|self: App|&self.size);
has_clock!(|self: App|&self.clock);
has_clips!(|self: App|self.pool.as_ref().expect("no clip pool").clips);
has_editor!(|self: App|self.editor.as_ref().expect("no editor"));
edn_provide!(u16: |self: App|{
    ":sample-h"  => if self.compact() { 0 } else { 5 },
    ":samples-w" => if self.compact() { 4 } else { 11 },
    ":samples-y" => if self.compact() { 1 } else { 0 },
    ":pool-w"    => if self.compact() { 5 } else {
        let w = self.size.w();
        if w > 60 { 20 } else if w > 40 { 15 } else { 10 }
    }
});
edn_provide!(Color: |self: App| { _ => return None });
edn_provide!(usize: |self: App| { _ => return None });
edn_provide!(isize: |self: App| { _ => return None });
edn_provide!(bool:  |self: App| { _ => return None });
edn_provide!(ArrangerSelection: |self: App| { _ => return None });
edn_provide!(Arc<RwLock<MidiClip>>: |self: App| { _ => return None });

//#[derive(Default)] pub struct Sequencer {
    //pub jack:      Arc<RwLock<JackConnection>>,
    //pub compact:   bool,
    //pub editor:    MidiEditor,
    //pub midi_buf:  Vec<Vec<Vec<u8>>>,
    //pub note_buf:  Vec<u8>,
    //pub perf:      PerfModel,
    //pub player:    MidiPlayer,
    //pub pool:      PoolModel,
    //pub selectors: bool,
    //pub size:      Measure<TuiOut>,
    //pub status:    bool,
    //pub transport: bool,
//}
//has_size!(<TuiOut>|self:Sequencer|&self.size);
//has_clock!(|self:Sequencer|&self.player.clock);
//has_clips!(|self:Sequencer|self.pool.clips);
//has_editor!(|self:Sequencer|self.editor);
//has_player!(|self:Sequencer|self.player);

//#[derive(Default)] pub struct Groovebox {
    //pub jack:     Arc<RwLock<JackConnection>>,
    //pub compact:  bool,
    //pub editor:   MidiEditor,
    //pub midi_buf: Vec<Vec<Vec<u8>>>,
    //pub note_buf: Vec<u8>,
    //pub perf:     PerfModel,
    //pub player:   MidiPlayer,
    //pub pool:     PoolModel,
    //pub sampler:  Sampler,
    //pub size:     Measure<TuiOut>,
    //pub status:   bool,
//}
//has_clock!(|self: Groovebox|self.player.clock());

//#[derive(Default)] pub struct Arranger {
    //pub clock:     Clock,
    //pub color:     ItemPalette,
    //pub compact:   bool,
    //pub editing:   AtomicBool,
    //pub editor:    MidiEditor,
    //pub jack:      Arc<RwLock<JackConnection>>,
    //pub midi_buf:  Vec<Vec<Vec<u8>>>,
    //pub midi_ins:  Vec<JackPort<MidiIn>>,
    //pub midi_outs: Vec<JackPort<MidiOut>>,
    //pub note_buf:  Vec<u8>,
    //pub perf:      PerfModel,
    //pub pool:      PoolModel,
    //pub scenes:    Vec<ArrangerScene>,
    //pub selected:  ArrangerSelection,
    //pub size:      Measure<TuiOut>,
    //pub splits:    [u16;2],
    //pub tracks:    Vec<ArrangerTrack>,
//}
//has_clock!(|self: Arranger|&self.clock);
//has_clips!(|self: Arranger|self.pool.clips);
//has_editor!(|self: Arranger|self.editor);
