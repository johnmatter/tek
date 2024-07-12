use crate::{core::*, model::*};

impl App {
    pub fn next_scene (&mut self) {
        self.scene_cursor = self.scenes.len().min(self.scene_cursor + 1);
    }
    pub fn prev_scene (&mut self) {
        self.scene_cursor = self.scene_cursor.saturating_sub(1);
    }
    fn new_scene_name (&self) -> String {
        format!("Scene {}", self.scenes.len() + 1)
    }
    pub fn add_scene (&mut self, name: Option<&str>) -> Usually<&mut Scene> {
        let clips = vec![None;self.tracks.len()];
        self.scenes.push(match name {
            Some(name) => Scene::new(name, clips),
            None       => Scene::new(&self.new_scene_name(), clips)
        });
        self.scene_cursor = self.scenes.len();
        Ok(&mut self.scenes[self.scene_cursor - 1])
    }
    pub fn add_scene_with_clips (
        &mut self,
        name: Option<&str>,
        clips: &[Option<usize>]
    ) -> Usually<&mut Scene> {
        let name = name.ok_or_else(||self.new_scene_name())?;
        self.scenes.push(Scene::new(&name, Vec::from(clips)));
        self.scene_cursor = self.scenes.len();
        Ok(&mut self.scenes[self.scene_cursor - 1])
    }
    pub fn scene (&self) -> Option<(usize, &Scene)> {
        match self.scene_cursor { 0 => None, _ => {
            let id = self.scene_cursor as usize - 1;
            self.scenes.get(id).map(|t|(id, t))
        } }
    }
    pub fn scene_mut (&mut self) -> Option<(usize, &mut Scene)> {
        match self.scene_cursor { 0 => None, _ => {
            let id = self.scene_cursor as usize - 1;
            self.scenes.get_mut(id).map(|t|(id, t))
        } }
    }
}

/// A collection of phrases to play on each track.
pub struct Scene {
    pub name:  String,
    pub clips: Vec<Option<usize>>,
}

impl Scene {
    fn new (name: impl AsRef<str>, clips: impl AsRef<[Option<usize>]>) -> Self {
        Self {
            name: name.as_ref().into(),
            clips: clips.as_ref().iter().map(|x|x.clone()).collect()
        }
    }
}
