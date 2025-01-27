use crate::*;
impl Tek {
    pub fn view_tracks (&self) -> impl Content<TuiOut> + use<'_> {
        let w = (self.size.w() as u16).saturating_sub(2 * self.w_sidebar());
        let data = (self.selected.track().unwrap_or(0), self.tracks().len());
        self.fmtd.write().unwrap().trks.update(Some(data), rewrite!(buf, "{}/{}", data.0, data.1));
        self.row(w, 1, self.button3("t", "track", self.fmtd.read().unwrap().trks.view.clone()),
                       self.per_track(|t, track|self.view_track_header(t, track)),
                       self.button2("T", "add track")) }
    fn view_track_header <'a> (
        &self, t: usize, track: &'a Track
    ) -> impl Content<TuiOut> + use<'a> {
        let active = self.selected().track() == Some(t+1);
        let name = &track.name;
        let fg = track.color.lightest.rgb;
        let bg = if active { track.color.light.rgb } else { track.color.base.rgb };
        let bg2 = Reset;//if t > 0 { self.tracks()[t - 1].color.base.rgb } else { Reset };
        let bfg = if active { Rgb(255,255,255) } else { Rgb(0,0,0) };
        Self::wrap(bg, fg, Tui::bold(true, Fill::x(Align::nw(name)))) }
    pub fn view_scenes (&self) -> impl Content<TuiOut> + use<'_> {
        let w_full = self.w();
        let h = self.h_tracks_area();
        let editing = self.is_editing();
        let selected_track = self.selected().track();
        let selected_scene = self.selected().scene();
        Tui::bg(Black, self.row_top(
            self.w_tracks_area(),
            h,
            Map::new(
                move||self.scenes_with_colors(editing, h),
                move|(s, scene, y1, y2, prev): SceneColor, _|self.view_scene_name(
                    w_full, (1 + y2 - y1) as u16, y1 as u16, s, scene, prev)),
            self.per_track(move|t, track|Map::new(
                move||self.scenes_with_track_colors(editing, h, t),
                move|(s, scene, y1, y2, prev): SceneColor, _|self.view_scene_track(
                    (1 + y2 - y1) as u16, y1 as u16,
                    scene, prev, s, t, editing, selected_track == Some(t+1), selected_scene))), ())) }
    fn scenes_with_colors (&self, editing: bool, h: u16) -> impl ScenesColors<'_> {
        self.scenes_sizes(editing, 2, 15).map_while(
            move|(s, scene, y1, y2)|if y2 as u16 > h {
                None
            } else { Some((s, scene, y1, y2, if s == 0 {
                None
            } else {
                Some(self.scenes[s-1].color)
            })) }) }
    fn view_scene_name (
        &self, width: u16, height: u16, offset: u16,
        s: usize, scene: &Scene, prev: Option<ItemPalette>,
    ) -> impl Content<TuiOut> + use<'_> {
        let bg   = scene.color;
        let fg   = scene.color.lightest.rgb;
        let name = Some(scene.name.clone());
        let cell = self.clip_cell(true, s, &bg, prev, name, " ⯈ ", fg);
        Fixed::x(width, map_south(offset, height, Fixed::y(height, cell))) }
    fn scenes_with_track_colors (&self, editing: bool, h: u16, t: usize) -> impl ScenesColors<'_> {
        self.scenes_sizes(editing, 2, 15).map_while(
            move|(s, scene, y1, y2)|if y2 as u16 > h {
                None
            } else { Some((s, scene, y1, y2, if s == 0 {
                None
            } else {
                Some(self.scenes[s-1].clips[t].as_ref()
                    .map(|c|c.read().unwrap().color)
                    .unwrap_or(ItemPalette::G[32]))
            })) }) }
    fn view_scene_track (
        &self, height: u16, offset: u16,
        scene: &Scene, prev: Option<ItemPalette>, s: usize, t: usize,
        editing: bool, same_track: bool, selected_scene: Option<usize>
    ) -> impl Content<TuiOut> + use<'_> {
        let (name, fg, bg) = if let Some(clip) = &scene.clips[t] {
            let clip = clip.read().unwrap();
            (Some(clip.name.clone()), clip.color.lightest.rgb, clip.color)
        } else {
            (None, Tui::g(96), ItemPalette::G[32])
        };
        let active = editing && same_track && selected_scene == Some(s+1);
        let edit = |x|Bsp::b(x, When(active, &self.editor));
        let cell = self.clip_cell(same_track, s, &bg, prev, name, " ⏹ ", fg);
        map_south(offset, height, edit(Fixed::y(height, cell))) }
    fn clip_cell <'a> (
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
        let selected = same_track && selected_scene == Some(scene+1);
        let neighbor = same_track && selected_scene == Some(scene);
        let is_last  = scene == self.scenes.len().saturating_sub(1);
        let colors   = Self::colors(color, prev, selected, neighbor, is_last);
        let content  = Fill::x(Align::w(Tui::fg(fg, Tui::bold(true, Bsp::e(icon, name)))));
        Phat { width: 0, height: 0, selected, content, colors, } }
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
    const TAB: &str = " Tab";
    pub fn view_scene_add (&self) -> impl Content<TuiOut> + use<'_> {
        let data = (self.selected().scene().unwrap_or(0), self.scenes().len());
        self.fmtd.write().unwrap().scns.update(Some(data), rewrite!(buf, "({}/{})", data.0, data.1));
        self.button3("S", "add scene", self.fmtd.read().unwrap().scns.view.clone()) }
}
