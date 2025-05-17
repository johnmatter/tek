use crate::*;

impl<'state> Context<'state, ClipCommand> for Arrangement {
    fn get <'source> (&'state self, iter: &mut TokenIter<'source>) -> Option<ClipCommand> {
        Context::get(&self, iter)
    }
}

#[tengri_proc::expose]
impl MidiClip {
    fn _todo_opt_bool_stub_ (&self) -> Option<bool> { todo!() }
    fn _todo_bool_stub_ (&self) -> bool { todo!() }
    fn _todo_usize_stub_ (&self) -> usize { todo!() }
    fn _todo_arc_str_stub_ (&self) -> Arc<str> { todo!() }
    fn _todo_item_theme_stub (&self) -> ItemTheme { todo!() }
    fn _todo_opt_item_theme_stub (&self) -> Option<ItemTheme> { todo!() }
}

#[tengri_proc::command(MidiClip)]
impl ClipCommand {
    fn set_color (clip: &mut MidiClip, color: Option<ItemTheme>) -> Perhaps<Self> {
        //(SetColor [t: usize, s: usize, c: ItemTheme]
            //clip.clip_set_color(t, s, c).map(|o|Self::SetColor(t, s, o)))));
            //("color"   [a: usize, b: usize] Some(Self::SetColor(a.unwrap(), b.unwrap(), ItemTheme::random())))
        todo!()
    }
    fn set_loop (clip: &mut MidiClip, looping: Option<bool>) -> Perhaps<Self> {
        //(SetLoop  [t: usize, s: usize, l: bool] cmd_todo!("\n\rtodo: {self:?}"))
            //("loop"    [a: usize, b: usize, c: bool] Some(Self::SetLoop(a.unwrap(), b.unwrap(), c.unwrap())))
        todo!()
    }
}

impl Arrangement {

}

impl ClipsView for Arrangement {}

impl<'a> ClipsView for ArrangerView<'a> {}

pub trait ClipsView: HasTrackScroll + HasSceneScroll + Send + Sync {
    fn scenes_clips_2 <'a> (&'a self, theme: ItemTheme) -> impl Content<TuiOut> + 'a {
        Fixed::y(self.scenes().len() as u16 * 2,
            Tui::bg(theme.darker.rgb,
                Align::w(Fill::x(Map::new(
                    ||self.scenes().iter().skip(self.scene_scroll()),
                    move|scene: &'a Scene, index|self.track_scenes(scene, index))))))
    }
    fn track_scenes (&self, scene: &Scene, scene_index: usize) -> impl Content<TuiOut> {
        Push::y(scene_index as u16 * 2u16, Fixed::xy(20, 2, Map::new(
            move||scene.clips.iter().skip(self.track_scroll()),
            move|clip: &Option<Arc<RwLock<MidiClip>>>, track_index|{
                let (theme, text) = if let Some(clip) = clip {
                    let clip = clip.read().unwrap();
                    (clip.color, clip.name.clone())
                } else {
                    (scene.color, Default::default())
                };
                Push::x(track_index as u16 * 14, Tui::bg(theme.dark.rgb, Bsp::e(
                    format!(" {scene_index:2} {track_index:2} "),
                    Tui::fg(Rgb(255, 255, 255),
                        Tui::bold(true, format!("{}", text))))))
            })))
    }
}
