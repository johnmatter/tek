use crate::*;

impl<'a> ArrangerView<'a> {

    /// Render track headers
    pub(crate) fn tracks (&'a self) -> impl Content<TuiOut> + 'a {
        let Self { width_side, width_mid, track_count, track_selected, is_editing, .. } = self;
        Tryptich::center(3)
            .left(*width_side,  button_3("t", "track", format!("{}", *track_count), *is_editing))
            .right(*width_side, button_2("T", "add track", *is_editing))
            .middle(*width_mid, per_track(*width_mid,
                ||self.tracks_with_sizes_scrolled(),
                |t, track|view_track_header(t, track, *track_selected == Some(t))))
    }

    /// Render scenes with clips
    pub(crate) fn scenes (&'a self) -> impl Content<TuiOut> + 'a {
        let Self {
            width, width_side, width_mid,
            scenes_height, scene_last, scene_selected,
            track_selected, is_editing, ..
        } = self;
        Tryptich::center(*scenes_height)
            .left(*width_side, Map::new(||self.scenes_with_scene_colors(),
                move|(index, scene, y1, y2, previous): SceneWithColor, _|view_scene_name(
                    *width,
                    (1 + y2 - y1) as u16,
                    y1 as u16,
                    index,
                    scene,
                    previous,
                    *scene_last == index,
                    *scene_selected
                )))
            .middle(*width_mid, per_track(*width_mid, ||self.tracks_with_sizes_scrolled(),
                move|track_index, track|Map::new(||self.scenes_with_track_colors(),
                    move|(scene_index, scene, y1, y2, prev_scene): SceneWithColor<'a>, _|
                        view_scene_clip(
                            *width_mid,
                            (1 + y2 - y1) as u16,
                            y1 as u16,
                            scene,
                            prev_scene,
                            scene_index,
                            track_index,
                            *is_editing,
                            *track_selected == Some(track_index),
                            *scene_selected,
                            *scene_last == scene_index,
                            &self.app.editor
                        ))))
    }

    fn scene_add (&'a self) -> impl Content<TuiOut> + 'a {
        let Self {
            scene_selected, scene_count, is_editing, app: Tek { view_cache, .. }, ..
        } = self;
        let data = (scene_selected.unwrap_or(0), *scene_count);
        view_cache.write().unwrap()
            .scns.update(Some(data), rewrite!(buf, "({}/{})", data.0, data.1));
        button_3("S", "add scene", view_cache.read().unwrap().scns.view.clone(), *is_editing)
    }

    fn track_counter (&'a self) -> Arc<RwLock<String>> {
        let Self {
            track_selected, track_count, app: Tek { view_cache, .. }, ..
        } = self;
        let data = (track_selected.unwrap_or(0), *track_count);
        view_cache.write().unwrap()
            .trks.update(Some(data), rewrite!(buf, "{}/{}", data.0, data.1));
        view_cache.read().unwrap().trks.view.clone()
    }

}

fn view_track_header <'a> (
    index: usize, track: &'a Track, active: bool
) -> impl Content<TuiOut> + use<'a> {
    let fg = track.color.lightest.rgb;
    let bg = if active { track.color.light.rgb } else { track.color.base.rgb };
    let bg2 = Reset;//if index > 0 { self.tracks()[index - 1].color.base.rgb } else { Reset };
    wrap(bg, fg, Tui::bold(true, Fill::x(Align::nw(&track.name))))
}

pub(crate) fn view_scene_name (
    width:  u16,
    height: u16,
    offset: u16,
    index:  usize,
    scene:  &Scene,
    prev:   Option<ItemPalette>,
    last:   bool,
    select: Option<usize>,
) -> impl Content<TuiOut> {
    Fill::x(map_south(offset, height, Fixed::y(height, view_scene_cell(
        " ⯈ ",
        Some(scene.name.clone()),
        last,
        select,
        true,
        index,
        &scene.color,
        prev,
        scene.color.lightest.rgb
    ))))
}

pub(crate) fn view_scene_clip <'a> (
    width:          u16,
    height:         u16,
    offset:         u16,
    scene:          &'a Scene,
    prev:           Option<ItemPalette>,
    scene_index:    usize,
    track_index:    usize,
    editing:        bool,
    same_track:     bool,
    scene_selected: Option<usize>,
    scene_is_last:  bool,
    editor:         &'a Option<MidiEditor>,
) -> impl Content<TuiOut> + use<'a> {
    let (name, fg, bg) = if let Some(clip) = &scene.clips[track_index] {
        let clip = clip.read().unwrap();
        (Some(clip.name.clone()), clip.color.lightest.rgb, clip.color)
    } else {
        (None, Tui::g(96), ItemPalette::G[32])
    };
    let active = editing && same_track && scene_selected == Some(scene_index);
    let edit = |x|Bsp::b(x, When(active, editor));
    map_south(offset, height, edit(Fixed::y(height, view_scene_cell(
        " ⏹ ",
        name,
        scene_is_last,
        scene_selected,
        same_track,
        scene_index,
        &bg,
        prev,
        fg
    ))))
}

pub(crate) fn view_scene_cell <'a> (
    icon:       &'a str,
    name:       Option<Arc<str>>,
    is_last:    bool,
    selected:   Option<usize>,
    same_track: bool,
    scene:      usize,
    color:      &ItemPalette,
    prev_color: Option<ItemPalette>,
    fg:         Color,
) -> impl Content<TuiOut> + use<'a> {
    Phat {
        width:   0,
        height:  0,
        content: Fill::x(Align::w(Tui::bold(true, Bsp::e(icon, name)))),
        colors:  Tek::colors(
            color,
            prev_color,
            same_track && selected == Some(scene),
            same_track && scene > 0 && selected == Some(scene - 1),
            is_last
        )
    }
}
