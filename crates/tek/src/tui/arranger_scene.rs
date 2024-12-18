use crate::*;
pub fn to_arranger_scene_command (input: &TuiInput, s: usize) -> Option<ArrangerCommand> {
    use KeyCode::{Char, Up, Down, Right, Enter, Delete};
    use ArrangerCommand      as Cmd;
    use ArrangerSelection    as Select;
    use ArrangerSceneCommand as Scene;
    Some(match input.event() {
        key_pat!(Char('w')) => Cmd::Select(if s > 0 { Select::Scene(s - 1) } else { Select::Mix }),
        key_pat!(Char('s')) => Cmd::Select(Select::Scene(s + 1)),
        key_pat!(Char('d')) => Cmd::Select(Select::Clip(0, s)),
        key_pat!(Char(',')) => Cmd::Scene(Scene::Swap(s, s - 1)),
        key_pat!(Char('.')) => Cmd::Scene(Scene::Swap(s, s + 1)),
        key_pat!(Char('<')) => Cmd::Scene(Scene::Swap(s, s - 1)),
        key_pat!(Char('>')) => Cmd::Scene(Scene::Swap(s, s + 1)),
        key_pat!(Char('q')) => Cmd::Scene(Scene::Play(s)),
        key_pat!(Delete)    => Cmd::Scene(Scene::Delete(s)),
        //key_pat!(Char('c')) => Cmd::Track(Scene::Color(s, ItemPalette::random())),
        _ => return None
    })
}
impl HasScenes<ArrangerScene> for ArrangerTui {
    fn scenes (&self) -> &Vec<ArrangerScene> {
        &self.scenes
    }
    fn scenes_mut (&mut self) -> &mut Vec<ArrangerScene> {
        &mut self.scenes
    }
    fn scene_add (&mut self, name: Option<&str>, color: Option<ItemPalette>)
        -> Usually<&mut ArrangerScene>
    {
        let name = name.map_or_else(||self.scene_default_name(), |x|x.to_string());
        let scene = ArrangerScene {
            name:  Arc::new(name.into()),
            clips: vec![None;self.tracks().len()],
            color: color.unwrap_or_else(||ItemPalette::random()),
        };
        self.scenes_mut().push(scene);
        let index = self.scenes().len() - 1;
        Ok(&mut self.scenes_mut()[index])
    }
    fn selected_scene (&self) -> Option<&ArrangerScene> {
        self.selected.scene().map(|s|self.scenes().get(s)).flatten()
    }
    fn selected_scene_mut (&mut self) -> Option<&mut ArrangerScene> {
        self.selected.scene().map(|s|self.scenes_mut().get_mut(s)).flatten()
    }
}
#[derive(Default, Debug, Clone)] pub struct ArrangerScene {
    /// Name of scene
    pub(crate) name:  Arc<RwLock<String>>,
    /// Clips in scene, one per track
    pub(crate) clips: Vec<Option<Arc<RwLock<Phrase>>>>,
    /// Identifying color of scene
    pub(crate) color: ItemPalette,
}
impl ArrangerSceneApi for ArrangerScene {
    fn name (&self) -> &Arc<RwLock<String>> {
        &self.name
    }
    fn clips (&self) -> &Vec<Option<Arc<RwLock<Phrase>>>> {
        &self.clips
    }
    fn color (&self) -> ItemPalette {
        self.color
    }
}
