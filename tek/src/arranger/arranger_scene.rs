use crate::*;
#[derive(Clone, Debug)]
pub enum ArrangerSceneCommand {
    Add,
    Delete(usize),
    Swap(usize, usize),
    SetSize(usize),
    SetZoom(usize),
    SetColor(usize, ItemPalette),
    Enqueue(usize),
}
command!(|self: ArrangerSceneCommand, state: Arranger|match self {
    Self::Add => {
        state.scene_add(None, None)?;
        None
    }
    Self::Delete(index) => {
        state.scene_del(index);
        None
    },
    Self::SetColor(index, color) => {
        let old = state.scenes[index].color;
        state.scenes[index].color = color;
        Some(Self::SetColor(index, old))
    },
    Self::Enqueue(scene) => {
        for track in 0..state.tracks.len() {
            state.tracks[track].player.enqueue_next(state.scenes[scene].clips[track].as_ref());
        }
        None
    },
    _ => None
});
impl Arranger {
    pub fn scene_add (&mut self, name: Option<&str>, color: Option<ItemPalette>)
        -> Usually<&mut ArrangerScene>
    {
        let scene = ArrangerScene {
            name:  name.map_or_else(||self.scene_default_name(), |x|x.to_string().into()),
            clips: vec![None;self.tracks.len()],
            color: color.unwrap_or_else(ItemPalette::random),
        };
        self.scenes.push(scene);
        let index = self.scenes.len() - 1;
        Ok(&mut self.scenes[index])
    }
    pub fn scene_del (&mut self, index: usize) {
        todo!("delete scene");
    }
    fn scene_default_name (&self) -> Arc<str> {
        format!("Sc{:3>}", self.scenes.len() + 1).into()
    }
    pub fn selected_scene (&self) -> Option<&ArrangerScene> {
        self.selected.scene().and_then(|s|self.scenes.get(s))
    }
    pub fn selected_scene_mut (&mut self) -> Option<&mut ArrangerScene> {
        self.selected.scene().and_then(|s|self.scenes.get_mut(s))
    }
    pub fn scenes_add (&mut self, n: usize) -> Usually<()> {
        let scene_color_1 = ItemColor::random();
        let scene_color_2 = ItemColor::random();
        for i in 0..n {
            let _scene = self.scene_add(None, Some(
                scene_color_1.mix(scene_color_2, i as f32 / n as f32).into()
            ))?;
        }
        Ok(())
    }
}
#[derive(Default, Debug, Clone)] pub struct ArrangerScene {
    /// Name of scene
    pub(crate) name:  Arc<str>,
    /// Clips in scene, one per track
    pub(crate) clips: Vec<Option<Arc<RwLock<MidiClip>>>>,
    /// Identifying color of scene
    pub(crate) color: ItemPalette,
}
impl ArrangerScene {
    pub fn name (&self) -> &Arc<str> {
        &self.name
    }
    pub fn clips (&self) -> &Vec<Option<Arc<RwLock<MidiClip>>>> {
        &self.clips
    }
    pub fn color (&self) -> ItemPalette {
        self.color
    }
    pub fn longest_name (scenes: &[Self]) -> usize {
        scenes.iter().map(|s|s.name.len()).fold(0, usize::max)
    }
    /// Returns the pulse length of the longest clip in the scene
    pub fn pulses (&self) -> usize {
        self.clips().iter().fold(0, |a, p|{
            a.max(p.as_ref().map(|q|q.read().unwrap().length).unwrap_or(0))
        })
    }
    /// Returns true if all clips in the scene are
    /// currently playing on the given collection of tracks.
    pub fn is_playing (&self, tracks: &[ArrangerTrack]) -> bool {
        self.clips().iter().any(|clip|clip.is_some()) && self.clips().iter().enumerate()
            .all(|(track_index, clip)|match clip {
                Some(c) => tracks
                    .get(track_index)
                    .map(|track|{
                        if let Some((_, Some(clip))) = track.player().play_clip() {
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
        match self.clips().get(index) { Some(Some(clip)) => Some(clip), _ => None }
    }
}
