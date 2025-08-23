use crate::*;

mod arranger_api;    pub use self::arranger_api::*;
mod arranger_clip;   pub use self::arranger_clip::*;
mod arranger_scenes; pub use self::arranger_scenes::*;
mod arranger_select; pub use self::arranger_select::*;
mod arranger_tracks; pub use self::arranger_tracks::*;
mod arranger_view;   pub use self::arranger_view::*;

def_sizes_iter!(ScenesSizes  => Scene);
def_sizes_iter!(TracksSizes  => Track);
def_sizes_iter!(InputsSizes  => MidiInput);
def_sizes_iter!(OutputsSizes => MidiOutput);
def_sizes_iter!(PortsSizes   => Arc<str>, [Connect]);

pub(crate) fn wrap (bg: Color, fg: Color, content: impl Content<TuiOut>) -> impl Content<TuiOut> {
    let left  = Tui::fg_bg(bg, Reset, Fixed::x(1, RepeatV("▐")));
    let right = Tui::fg_bg(bg, Reset, Fixed::x(1, RepeatV("▌")));
    Bsp::e(left, Bsp::w(right, Tui::fg_bg(fg, bg, content)))
}

#[derive(Default, Debug)] pub struct Arrangement {
    /// Project name.
    pub name:         Arc<str>,
    /// Base color.
    pub color:        ItemTheme,
    /// Jack client handle
    pub jack:         Jack<'static>,
    /// Source of time
    pub clock:        Clock,
    /// Allows one MIDI clip to be edited
    pub editor:       Option<MidiEditor>,
    /// List of global midi inputs
    pub midi_ins:     Vec<MidiInput>,
    /// List of global midi outputs
    pub midi_outs:    Vec<MidiOutput>,
    /// List of global audio inputs
    pub audio_ins:    Vec<AudioInput>,
    /// List of global audio outputs
    pub audio_outs:   Vec<AudioOutput>,
    /// Last track number (to avoid duplicate port names)
    pub track_last:   usize,
    /// List of tracks
    pub tracks:       Vec<Track>,
    /// Scroll offset of tracks
    pub track_scroll: usize,
    /// List of scenes
    pub scenes:       Vec<Scene>,
    /// Scroll offset of scenes
    pub scene_scroll: usize,
    /// Selected UI element
    pub selection:    Selection,
    /// Contains a render of the project arrangement, redrawn on update.
    /// TODO rename to "render_cache" or smth
    pub arranger:     Arc<RwLock<Buffer>>,
    /// Display size
    pub size:         Measure<TuiOut>,
    /// Display size of clips area
    pub inner_size:   Measure<TuiOut>,
}
impl HasJack<'static> for Arrangement {
    fn jack (&self) -> &Jack<'static> {
        &self.jack
    }
}
has!(Jack<'static>:      |self: Arrangement|self.jack);
has!(Clock:              |self: Arrangement|self.clock);
has!(Selection:          |self: Arrangement|self.selection);
has!(Vec<MidiInput>:     |self: Arrangement|self.midi_ins);
has!(Vec<MidiOutput>:    |self: Arrangement|self.midi_outs);
has!(Vec<Scene>:         |self: Arrangement|self.scenes);
has!(Vec<Track>:         |self: Arrangement|self.tracks);
has!(Measure<TuiOut>:    |self: Arrangement|self.size);
has!(Option<MidiEditor>: |self: Arrangement|self.editor);
maybe_has!(Track:      |self: Arrangement|
    { Has::<Selection>::get(self).track().map(|index|Has::<Vec<Track>>::get(self).get(index)).flatten() };
    { Has::<Selection>::get(self).track().map(|index|Has::<Vec<Track>>::get_mut(self).get_mut(index)).flatten() });
maybe_has!(Scene:      |self: Arrangement|
    { Has::<Selection>::get(self).track().map(|index|Has::<Vec<Scene>>::get(self).get(index)).flatten() };
    { Has::<Selection>::get(self).track().map(|index|Has::<Vec<Scene>>::get_mut(self).get_mut(index)).flatten() });
//take!(MidiInputCommand  |state: Arrangement, iter|state.selected_midi_in().as_ref()
    //.map(|t|Take::take(t, iter)).transpose().map(|x|x.flatten()));
//take!(MidiOutputCommand |state: Arrangement, iter|state.selected_midi_out().as_ref()
    //.map(|t|Take::take(t, iter)).transpose().map(|x|x.flatten()));
//take!(DeviceCommand|state: Arrangement, iter|state.selected_device().as_ref()
    //.map(|t|Take::take(t, iter)).transpose().map(|x|x.flatten()));
//take!(TrackCommand |state: Arrangement, iter|state.selected_track().as_ref()
    //.map(|t|Take::take(t, iter)).transpose().map(|x|x.flatten()));
//take!(SceneCommand |state: Arrangement, iter|state.selected_scene().as_ref()
    //.map(|t|Take::take(t, iter)).transpose().map(|x|x.flatten()));
//take!(ClipCommand  |state: Arrangement, iter|state.selected_clip().as_ref()
    //.map(|t|Take::take(t, iter)).transpose().map(|x|x.flatten()));
#[tengri_proc::expose] impl Arrangement {
    fn selected_midi_in  (&self) -> Option<MidiInput>  { todo!() }
    fn selected_midi_out (&self) -> Option<MidiOutput> { todo!() }
    fn selected_device   (&self) -> Option<Device>     { todo!() }
    fn selected_track    (&self) -> Option<Track>      { todo!() }
    fn selected_scene    (&self) -> Option<Scene>      { todo!() }
    fn selected_clip     (&self) -> Option<MidiClip>   { todo!() }
    fn _todo_usize_stub_ (&self) -> usize { todo!() }
    fn _todo_arc_str_stub_ (&self) -> Arc<str> { todo!() }
    fn _todo_item_theme_stub (&self) -> ItemTheme { todo!() }
    fn _todo_opt_item_theme_stub (&self) -> Option<ItemTheme> { todo!() }
    fn select_nothing (&self) -> Selection {
        Selection::Nothing
    }
}
impl Arrangement {
    /// Width of display
    pub fn w (&self) -> u16 {
        self.size.w() as u16
    }
    /// Width allocated for sidebar.
    pub fn w_sidebar (&self, is_editing: bool) -> u16 {
        self.w() / if is_editing { 16 } else { 8 } as u16
    }
    /// Width available to display tracks.
    pub fn w_tracks_area (&self, is_editing: bool) -> u16 {
        self.w().saturating_sub(self.w_sidebar(is_editing))
    }
    /// Height of display
    pub fn h (&self) -> u16 {
        self.size.h() as u16
    }
    /// Height taken by visible device slots.
    pub fn h_devices (&self) -> u16 {
        2
        //1 + self.devices_with_sizes().last().map(|(_, _, _, _, y)|y as u16).unwrap_or(0)
    }
    /// Get the active track
    pub fn get_track (&self) -> Option<&Track> {
        let index = self.selection().track()?;
        Has::<Vec<Track>>::get(self).get(index)
    }
    /// Get a mutable reference to the active track
    pub fn get_track_mut (&mut self) -> Option<&mut Track> {
        let index = self.selection().track()?;
        Has::<Vec<Track>>::get_mut(self).get_mut(index)
    }
    /// Get the active scene
    pub fn get_scene (&self) -> Option<&Scene> {
        let index = self.selection().scene()?;
        Has::<Vec<Scene>>::get(self).get(index)
    }
    /// Get a mutable reference to the active scene
    pub fn get_scene_mut (&mut self) -> Option<&mut Scene> {
        let index = self.selection().scene()?;
        Has::<Vec<Scene>>::get_mut(self).get_mut(index)
    }
    /// Get the active clip
    pub fn get_clip (&self) -> Option<Arc<RwLock<MidiClip>>> {
        self.get_scene()?.clips.get(self.selection().track()?)?.clone()
    }
    /// Put a clip in a slot
    pub fn clip_put (
        &mut self, track: usize, scene: usize, clip: Option<Arc<RwLock<MidiClip>>>
    ) -> Option<Arc<RwLock<MidiClip>>> {
        let old = self.scenes[scene].clips[track].clone();
        self.scenes[scene].clips[track] = clip;
        old
    }
    /// Change the color of a clip, returning the previous one
    pub fn clip_set_color (&self, track: usize, scene: usize, color: ItemTheme)
        -> Option<ItemTheme>
    {
        self.scenes[scene].clips[track].as_ref().map(|clip|{
            let mut clip = clip.write().unwrap();
            let old = clip.color.clone();
            clip.color = color.clone();
            panic!("{color:?} {old:?}");
            old
        })
    }
    /// Toggle looping for the active clip
    pub fn toggle_loop (&mut self) {
        if let Some(clip) = self.get_clip() {
            clip.write().unwrap().toggle_loop()
        }
    }
}

#[cfg(feature = "sampler")]
impl Arrangement {
    /// Get the first sampler of the active track
    pub fn sampler (&self) -> Option<&Sampler> {
        self.get_track()?.sampler(0)
    }
    /// Get the first sampler of the active track
    pub fn sampler_mut (&mut self) -> Option<&mut Sampler> {
        self.get_track_mut()?.sampler_mut(0)
    }
}

impl ScenesView for Arrangement {
    fn h_scenes (&self) -> u16 {
        (self.height() as u16).saturating_sub(20)
    }
    fn w_side (&self) -> u16 {
        (self.width() as u16 * 2 / 10).max(20)
    }
    fn w_mid (&self) -> u16 {
        (self.width() as u16).saturating_sub(2 * self.w_side()).max(40)
    }
}
