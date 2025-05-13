use crate::*;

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

impl<T: Has<Vec<Scene>> + Send + Sync> HasScenes for T {}

pub trait HasScenes: Has<Vec<Scene>> + Send + Sync {
    fn scenes (&self) -> &Vec<Scene> {
        Has::<Vec<Scene>>::get(self)
    }
    fn scenes_mut (&self) -> &mut Vec<Scene> {
        Has::<Vec<Scene>>::get_mut(self)
    }
    fn scenes_with_sizes (
        &self, 
        editing:        bool,
        height:         usize,
        larger:         usize,
        selected_track: Option<usize>,
        selected_scene: Option<usize>,
    ) -> impl ScenesSizes<'_> {
        let mut y = 0;
        self.scenes().iter().enumerate().map(move|(s, scene)|{
            let active = editing && selected_track.is_some() && selected_scene == Some(s);
            let height = if active { larger } else { height };
            let data   = (s, scene, y, y + height);
            y += height;
            data
        })
    }
    /// Generate the default name for a new scene
    fn scene_default_name (&self) -> Arc<str> {
        format!("Sc{:3>}", self.scenes().len() + 1).into()
    }
    fn scene_longest_name (&self) -> usize {
        self.scenes().iter().map(|s|s.name.len()).fold(0, usize::max)
    }
}

impl<T: Has<Option<Scene>> + Send + Sync> HasScene for T {}

pub trait HasScene: Has<Option<Scene>> + Send + Sync {
    fn scene (&self) -> Option<&Scene> {
        Has::<Option<Scene>>::get(self)
    }
    fn scene_mut (&mut self) -> Option<&mut Scene> {
        Has::<Option<Scene>>::get_mut(self)
    }
}

impl<'a> ArrangerView<'a> {
    /// Default scene height.
    pub(crate) const H_SCENE: usize = 2;
    /// Default editor height.
    pub(crate) const H_EDITOR: usize = 15;

    /// Render scenes with clips
    pub(crate) fn scenes (&'a self, editor: Option<MidiEditor>) -> impl Content<TuiOut> + 'a {

        /// A scene with size and color.
        type SceneWithColor<'a> = (usize, &'a Scene, usize, usize, Option<ItemTheme>);

        let Self {
            arrangement,
            width, width_side, width_mid,
            scenes_height, scene_last, scene_selected,
            track_selected, is_editing, ..
        } = self;

        let selection = Has::<Option<Selection>>::get(*arrangement);
        let (selected_track, selected_scene) = match selection {
            Some(Selection::Track(t)) => (Some(*t), None),
            Some(Selection::Scene(s)) => (None, Some(*s)),
            Some(Selection::TrackClip { track, scene }) => (Some(*track), Some(*scene)),
            _ => (None, None)
        };

        let scenes_with_scene_colors = ||arrangement.scenes_with_sizes(
            *is_editing,
            Self::H_SCENE,
            Self::H_EDITOR,
            selected_track,
            selected_scene,
        ).map_while(|(s, scene, y1, y2)|if y2 as u16 > *scenes_height {
            None
        } else {
            Some((s, scene, y1, y2, if s == 0 {
                None
            } else {
                Some(arrangement.scenes()[s-1].color)
            }))
        });

        let scene_header = |(s, scene, y1, y2, previous): SceneWithColor, _|{
            let height     = (1 + y2 - y1) as u16;
            let name       = Some(scene.name.clone());
            let content    = Fill::x(Align::w(Tui::bold(true, Bsp::e(" ⯈ ", name))));
            let same_track = true;
            let selected   = same_track && *scene_selected == Some(s);
            let neighbor   = same_track && s > 0 && *scene_selected == Some(s - 1);
            let is_last    = *scene_last == s;
            let theme      = scene.color;
            let fg = theme.lightest.rgb;
            let bg = if selected { theme.light } else { theme.base }.rgb;
            let hi = if let Some(previous) = previous {
                if neighbor {
                    previous.light.rgb
                } else {
                    previous.base.rgb
                }
            } else {
                Reset
            };
            let lo = if is_last {
                Reset
            } else if selected {
                theme.light.rgb
            } else {
                theme.base.rgb
            };
            Fill::x(map_south(y1 as u16, height, Fixed::y(height, Phat {
                width: 0, height: 0, content, colors: [fg, bg, hi, lo]
            })))
        };

        let scenes_with_track_colors = |track: usize| arrangement.scenes_with_sizes(
            self.is_editing,
            Self::H_SCENE,
            Self::H_EDITOR,
            selected_track,
            selected_scene,
        ).map_while(|(s, scene, y1, y2)|if y2 as u16 > self.scenes_height {
            None
        } else {
            Some((s, scene, y1, y2, if s == 0 {
                None
            } else {
                Some(self.arrangement.scenes[s-1].clips[track].as_ref()
                    .map(|c|c.read().unwrap().color)
                    .unwrap_or(ItemTheme::G[32]))
            }))
        });

        let scene_track_clips = |track_index, track|Map::new(
            ||scenes_with_track_colors(track_index),
            |(s, scene, y1, y2, previous): SceneWithColor<'a>, _|{
                let (name, theme) = if let Some(clip) = &scene.clips[track_index] {
                    let clip = clip.read().unwrap();
                    (Some(clip.name.clone()), clip.color)
                } else {
                    (None, ItemTheme::G[32])
                };
                let height     = (1 + y2 - y1) as u16;
                let content    = Fill::x(Align::w(Tui::bold(true, Bsp::e(" ⏹ ", name))));
                let same_track = *track_selected == Some(track_index);
                let selected   = same_track && *scene_selected == Some(s);
                let neighbor   = same_track && s > 0 && *scene_selected == Some(s - 1);
                let is_last    = *scene_last == s;
                let fg = theme.lightest.rgb;
                let bg = if selected { theme.light } else { theme.base }.rgb;
                let hi = if let Some(previous) = previous {
                    if neighbor {
                        previous.light.rgb
                    } else {
                        previous.base.rgb
                    }
                } else {
                    Reset
                };
                let lo = if is_last {
                    Reset
                } else if selected {
                    theme.light.rgb
                } else {
                    theme.base.rgb
                };
                map_south(y1 as u16, height, Bsp::b(Fixed::y(height, Phat {
                    width: 0, height: 0, content, colors: [fg, bg, hi, lo]
                }), When(
                    *is_editing && same_track && *scene_selected == Some(s),
                    editor
                )))
            });

        Tryptich::center(*scenes_height)
            .left(*width_side, Map::new(
                ||scenes_with_scene_colors(), 
                scene_header))
            .middle(*width_mid, per_track(
                *width_mid,
                ||self.tracks_with_sizes_scrolled(),
                scene_track_clips))
    }

}

impl Arrangement {
    /// Add multiple scenes
    pub fn scenes_add (&mut self, n: usize) -> Usually<()> {
        let scene_color_1 = ItemColor::random();
        let scene_color_2 = ItemColor::random();
        for i in 0..n {
            let _ = self.scene_add(None, Some(
                scene_color_1.mix(scene_color_2, i as f32 / n as f32).into()
            ))?;
        }
        Ok(())
    }

    /// Add a scene
    pub fn scene_add (&mut self, name: Option<&str>, color: Option<ItemTheme>)
        -> Usually<(usize, &mut Scene)>
    {
        let scene = Scene {
            name:  name.map_or_else(||self.scene_default_name(), |x|x.to_string().into()),
            clips: vec![None;self.tracks().len()],
            color: color.unwrap_or_else(ItemTheme::random),
        };
        self.scenes_mut().push(scene);
        let index = self.scenes().len() - 1;
        Ok((index, &mut self.scenes_mut()[index]))
    }
}
