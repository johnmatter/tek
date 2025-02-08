use crate::*;
impl Tek {
    const TAB:           &str  = " Tab";
    const TRACK_SPACING: usize = 0;
    const H_SCENE:       usize = 2;
    const H_EDITOR:      usize = 15;

    pub(crate) fn w_tracks_area (&self) -> u16 {
        self.w().saturating_sub(2 * self.w_sidebar())
    }
    pub(crate) fn w_tracks (&self) -> u16 {
        self.tracks_sizes().last().map(|(_, _, _, x)|x as u16).unwrap_or(0)
    }
    fn track_scrollbar (&self) -> impl Content<TuiOut> + use<'_> {
        Fill::x(Fixed::y(1, ScrollbarH {
            offset: self.track_scroll,
            length: self.w_tracks_area() as usize,
            total:  self.w_tracks()      as usize,
        }))
    }
    pub(crate) fn h_tracks_area (&self) -> u16 {
        self.h().saturating_sub(self.h_inputs() + self.h_outputs() + 10)
    }
    pub(crate) fn h_scenes (&self) -> u16 {
        self.scenes_sizes(self.is_editing(), Self::H_SCENE, Self::H_EDITOR).last().map(|(_, _, _, y)|y as u16).unwrap_or(0)
    }
    fn scene_scrollbar (&self) -> impl Content<TuiOut> + use<'_> {
        Fill::y(Fixed::x(1, ScrollbarV {
            offset: self.scene_scroll,
            length: self.h_tracks_area() as usize,
            total:  self.h_scenes()      as usize,
        }))
    }
    fn tracks_sizes <'a> (&'a self) -> impl TracksSizes<'a> {
        let editing = self.is_editing();
        let bigger  = self.editor_w();
        let mut x = 0;
        let active = match self.selected() {
            Selection::Track(t)   if editing => Some(t),
            Selection::Clip(t, _) if editing => Some(t),
            _ => None
        };
        self.tracks().iter().enumerate().map(move |(index, track)|{
            let width = if Some(index) == active.copied() { bigger } else { track.width.max(8) };
            let data = (index, track, x, x + width);
            x += width + Self::TRACK_SPACING;
            data
        })
    }
    fn scenes_sizes (&self, editing: bool, height: usize, larger: usize) -> impl ScenesSizes<'_> {
        let (selected_track, selected_scene) = match self.selected() {
            Selection::Track(t)   => (Some(*t), None),
            Selection::Scene(s)   => (None,     Some(*s)),
            Selection::Clip(t, s) => (Some(*t), Some(*s)),
            _ => (None, None)
        };
        let mut y = 0;
        self.scenes().iter().enumerate().map(move|(s, scene)|{
            let active = editing && selected_track.is_some() && selected_scene == Some(s);
            let height = if active { larger } else { height };
            let data   = (s, scene, y, y + height);
            y += height;
            data
        })
    }
    fn scenes_with_colors (&self, editing: bool, h: u16) -> impl ScenesColors<'_> {
        self.scenes_sizes(editing, Self::H_SCENE, Self::H_EDITOR).map_while(
            move|(s, scene, y1, y2)|if y2 as u16 > h {
                None
            } else { Some((s, scene, y1, y2, if s == 0 {
                None
            } else {
                Some(self.scenes[s-1].color)
            }))
        })
    }
    fn scenes_with_track_colors (&self, editing: bool, h: u16, t: usize) -> impl ScenesColors<'_> {
        self.scenes_sizes(editing, Self::H_SCENE, Self::H_EDITOR).map_while(
            move|(s, scene, y1, y2)|if y2 as u16 > h {
                None
            } else { Some((s, scene, y1, y2, if s == 0 {
                None
            } else {
                Some(self.scenes[s-1].clips[t].as_ref()
                    .map(|c|c.read().unwrap().color)
                    .unwrap_or(ItemPalette::G[32]))
            }))
        })
    }

    fn per_track <'a, T: Content<TuiOut> + 'a> (
        &'a self, f: impl Fn(usize, &'a Track)->T + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        self.per_track_top(move|index, track|Fill::y(Align::y(f(index, track))))
    }

    pub(crate) fn per_track_top <'a, T: Content<TuiOut> + 'a> (
        &'a self, f: impl Fn(usize, &'a Track)->T + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        let width  = self.w_tracks_area();
        let filter = move|(t, track, x1, x2)|if x2 as u16 >= width {None} else {Some((t, track, x1, x2))};
        let tracks = move||self.tracks_sizes().map_while(filter);
        Align::x(Tui::bg(Reset, Map::new(tracks, move|(index, track, x1, x2), _|{
            let width   = (x2 - x1) as u16;
            map_east(x1 as u16, width, Fixed::x(width, Tui::fg_bg(
                track.color.lightest.rgb,
                track.color.base.rgb,
                f(index, track))))
        })))
    }

    pub fn view_tracks (&self) -> impl Content<TuiOut> + use<'_> {
        let w = (self.size.w() as u16).saturating_sub(2 * self.w_sidebar());
        let data = (self.selected.track().unwrap_or(0), self.tracks().len());
        self.fmtd.write().unwrap().trks.update(Some(data), rewrite!(buf, "{}/{}", data.0, data.1));
        self.row(w, 1, self.button_3("t", "track", self.fmtd.read().unwrap().trks.view.clone()),
                       self.per_track(|t, track|self.view_track_header(t, track)),
                       self.button_2("T", "add track"))
    }

    fn view_track_header <'a> (&self, t: usize, track: &'a Track) -> impl Content<TuiOut> + use<'a> {
        let active = self.selected().track() == Some(t);
        let name = &track.name;
        let fg = track.color.lightest.rgb;
        let bg = if active { track.color.light.rgb } else { track.color.base.rgb };
        let bg2 = Reset;//if t > 0 { self.tracks()[t - 1].color.base.rgb } else { Reset };
        let bfg = if active { Rgb(255,255,255) } else { Rgb(0,0,0) };
        Self::wrap(bg, fg, Tui::bold(true, Fill::x(Align::nw(name))))
    }

    pub fn view_scenes (&self) -> impl Content<TuiOut> + use<'_> {
        let editing = self.is_editing();
        let w       = self.w_tracks_area();
        let w_full  = self.w();
        let h       = self.h_scenes();
        let h_area  = self.h_tracks_area();
        let selected_track = self.selected().track();
        let selected_scene = self.selected().scene();
        Tui::bg(Reset, Bsp::s(self.track_scrollbar(), Bsp::e(self.scene_scrollbar(),
            Fixed::y(self.h_tracks_area(), self.row(self.w_tracks_area(), h,
                Map::new(
                    move||self.scenes_with_colors(editing, h_area),
                    move|(s, scene, y1, y2, prev): SceneColor, _|self.view_scene_name(
                        w_full, (1 + y2 - y1) as u16, y1 as u16, s, scene, prev)),
                self.per_track(move|t, track|Map::new(
                    move||self.scenes_with_track_colors(editing, h_area, t),
                    move|(s, scene, y1, y2, prev): SceneColor, _|self.view_scene_clip(
                        w, (1 + y2 - y1) as u16, y1 as u16,
                        scene, prev, s, t, editing, selected_track == Some(t), selected_scene))),
                () )))))
    }

    fn view_scene_name (
        &self, width: u16, height: u16, offset: u16,
        s: usize, scene: &Scene, prev: Option<ItemPalette>,
    ) -> impl Content<TuiOut> + use<'_> {
        let bg   = scene.color;
        let fg   = scene.color.lightest.rgb;
        let name = Some(scene.name.clone());
        let cell = self.view_scene_cell(true, s, &bg, prev, name, " ⯈ ", fg);
        Fill::x(map_south(offset, height, Fixed::y(height, cell)))
    }

    fn view_scene_clip (
        &self, width: u16, height: u16, offset: u16,
        scene: &Scene, prev: Option<ItemPalette>, s: usize, t: usize,
        editing: bool, same_track: bool, selected_scene: Option<usize>
    ) -> impl Content<TuiOut> + use<'_> {
        let (name, fg, bg) = if let Some(clip) = &scene.clips[t] {
            let clip = clip.read().unwrap();
            (Some(clip.name.clone()), clip.color.lightest.rgb, clip.color)
        } else {
            (None, Tui::g(96), ItemPalette::G[32])
        };
        let active = editing && same_track && selected_scene == Some(s);
        let edit = |x|Bsp::b(x, When(active, &self.editor));
        let cell = self.view_scene_cell(same_track, s, &bg, prev, name, " ⏹ ", fg);
        map_south(offset, height, edit(Fixed::y(height, cell)))
    }

    fn view_scene_cell <'a> (
        &self,
        same_track: bool,
        scene: usize,
        color: &ItemPalette,
        prev: Option<ItemPalette>,
        name: Option<Arc<str>>,
        icon: &'a str,
        fg: Color,
    ) -> impl Content<TuiOut> + use<'a> {
        let selected_scene = self.selected().scene();
        let selected = same_track && selected_scene == Some(scene);
        let neighbor = same_track && scene > 0 && selected_scene == Some(scene - 1);
        let is_last  = scene == self.scenes.len().saturating_sub(1);
        Phat {
            width:  0,
            height: 0,
            colors: Self::colors(color, prev, selected, neighbor, is_last),
            content: Fill::x(Align::w(Tui::bold(true, Bsp::e(icon, name))))
        }
    }

    pub fn view_scene_add (&self) -> impl Content<TuiOut> + use<'_> {
        let data = (self.selected().scene().unwrap_or(0), self.scenes().len());
        self.fmtd.write().unwrap().scns.update(Some(data), rewrite!(buf, "({}/{})", data.0, data.1));
        self.button_3("S", "add scene", self.fmtd.read().unwrap().scns.view.clone())
    }
}
impl Tek {
    fn colors (
        theme: &ItemPalette, prev: Option<ItemPalette>,
        selected: bool, neighbor: bool, is_last: bool,
    ) -> [Color;4] {
        let fg = theme.lightest.rgb;
        let bg = if selected { theme.light } else { theme.base }.rgb;
        let hi = Self::color_hi(prev, neighbor);
        let lo = Self::color_lo(theme, is_last, selected);
        [fg, bg, hi, lo] }
    fn color_hi (prev: Option<ItemPalette>, neighbor: bool) -> Color {
        prev.map(|prev|if neighbor { prev.light.rgb } else { prev.base.rgb }).unwrap_or(Reset) }
    fn color_lo (theme: &ItemPalette, is_last: bool, selected: bool) -> Color {
        if is_last { Reset } else if selected { theme.light.rgb } else { theme.base.rgb } }
}
