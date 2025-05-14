use crate::*;

impl<'state> Context<'state, SceneCommand> for Arrangement {
    fn get <'source> (&'state self, iter: &mut TokenIter<'source>) -> Option<SceneCommand> {
        Context::get(&self, iter)
    }
}

#[tengri_proc::expose]
impl Scene {
    fn _todo_opt_bool_stub_ (&self) -> Option<bool> { todo!() }
    fn _todo_usize_stub_ (&self) -> usize { todo!() }
    fn _todo_arc_str_stub_ (&self) -> Arc<str> { todo!() }
    fn _todo_item_theme_stub (&self) -> ItemTheme { todo!() }
}

#[tengri_proc::command(Scene)]
impl SceneCommand {
    fn set_name (scene: &mut Scene, mut name: Arc<str>) -> Perhaps<Self> {
        std::mem::swap(&mut scene.name, &mut name);
        Ok(Some(Self::SetName { name }))
    }
    fn set_color (scene: &mut Scene, mut color: ItemTheme) -> Perhaps<Self> {
        std::mem::swap(&mut scene.color, &mut color);
        Ok(Some(Self::SetColor { color }))
    }
    fn set_size (scene: &mut Scene, size: usize) -> Perhaps<Self> {
        todo!()
    }
    fn set_zoom (scene: &mut Scene, zoom: usize) -> Perhaps<Self> {
        todo!()
    }
}

impl<T: Has<Option<Scene>> + Send + Sync> HasScene for T {}

pub trait HasScene: Has<Option<Scene>> + Send + Sync {
    fn scene (&self) -> Option<&Scene> {
        Has::<Option<Scene>>::get(self).as_ref()
    }
    fn scene_mut (&mut self) -> &mut Option<Scene> {
        Has::<Option<Scene>>::get_mut(self)
    }
}

#[derive(Debug, Default)]
pub struct Scene {
    /// Name of scene
    pub name:  Arc<str>,
    /// Identifying color of scene
    pub color: ItemTheme,
    /// Clips in scene, one per track
    pub clips: Vec<Option<Arc<RwLock<MidiClip>>>>,
}

impl Scene {
    /// Returns the pulse length of the longest clip in the scene
    pub fn pulses (&self) -> usize {
        self.clips.iter().fold(0, |a, p|{
            a.max(p.as_ref().map(|q|q.read().unwrap().length).unwrap_or(0))
        })
    }
    /// Returns true if all clips in the scene are
    /// currently playing on the given collection of tracks.
    pub fn is_playing (&self, tracks: &[Track]) -> bool {
        self.clips.iter().any(|clip|clip.is_some()) && self.clips.iter().enumerate()
            .all(|(track_index, clip)|match clip {
                Some(c) => tracks
                    .get(track_index)
                    .map(|track|{
                        if let Some((_, Some(clip))) = track.sequencer().play_clip() {
                            *clip.read().unwrap() == *c.read().unwrap()
                        } else {
                            false
                        }
                    })
                    .unwrap_or(false),
                None => true
            })
    }
    pub fn clip (&self, index: usize) -> Option<&Arc<RwLock<MidiClip>>> {
        match self.clips.get(index) { Some(Some(clip)) => Some(clip), _ => None }
    }
}
