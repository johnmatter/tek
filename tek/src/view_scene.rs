use crate::*;
impl Tek {
    const H_SCENE:  usize = 2;
    const H_EDITOR: usize = 15;
    pub(crate) fn h_scenes (&self, editing: bool, height: usize, larger: usize) -> u16 {
        self.scenes_sizes(editing, height, larger).last().map(|(_, _, _, y)|y as u16).unwrap_or(0) }
    pub(crate) fn scenes_sizes (&self, editing: bool, height: usize, larger: usize) -> impl ScenesSizes<'_> {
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
            data})}
    fn scene_scrollbar (&self) -> impl Content<TuiOut> + use<'_> {
        Bsp::s(Tui::fg_bg(Rgb(255,255,255), Rgb(0,0,0),"▲"),
            Bsp::n(Tui::fg_bg(Rgb(255,255,255), Rgb(0,0,0),"▼"), Bsp::a(
                Fill::y(Align::nw(Fixed::xy(1, 1, Tui::fg(Rgb(255,255,255), "┃")))),
                Fill::y(Fixed::x(1, Tui::fg(Rgb(0,0,0), RepeatV("┊")))),
            ))) }
    fn track_scrollbar (&self) -> impl Content<TuiOut> + use<'_> {
        Bsp::e(Tui::fg_bg(Rgb(255,255,255), Rgb(0,0,0), "🞀"),
            Bsp::w(Tui::fg_bg(Rgb(255,255,255), Rgb(0,0,0), "🞂"), Bsp::a(
                Fill::x(Align::nw(Fixed::xy(1, 1, Tui::fg(Rgb(255,255,255), "━")))),
                Fill::x(Fixed::y(1, Tui::fg(Rgb(0,0,0), RepeatH("┈")))),
            ))) }
    pub fn view_scenes (&self) -> impl Content<TuiOut> + use<'_> {
        let w_full = self.w();
        let w = self.w_tracks_area();
        let h_area = self.h_tracks_area();
        let editing = self.is_editing();
        let selected_track = self.selected().track();
        let selected_scene = self.selected().scene();
        let h = self.h_scenes(editing, Self::H_SCENE, Self::H_EDITOR);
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
                () ))))) }
    fn scenes_with_colors (&self, editing: bool, h: u16) -> impl ScenesColors<'_> {
        self.scenes_sizes(editing, Self::H_SCENE, Self::H_EDITOR).map_while(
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
        let cell = self.view_scene_cell(true, s, &bg, prev, name, " ⯈ ", fg);
        Fill::x(map_south(offset, height, Fixed::y(height, cell))) }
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
            })) }) }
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
        map_south(offset, height, edit(Fixed::y(height, cell))) }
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
        let colors   = Self::colors(color, prev, selected, neighbor, is_last);
        Self::cell(icon, name, colors) }
    fn cell <'a> (
        icon: &'a str, name: Option<Arc<str>>, colors: [Color;4]
    ) -> impl Content<TuiOut> + use<'a>  {
        let content = Fill::x(Align::w(Tui::bold(true, Bsp::e(icon, name))));
        Phat { width: 0, height: 0, content, colors, } }
    const TAB: &str = " Tab";
    pub fn view_scene_add (&self) -> impl Content<TuiOut> + use<'_> {
        let data = (self.selected().scene().unwrap_or(0), self.scenes().len());
        self.fmtd.write().unwrap().scns.update(Some(data), rewrite!(buf, "({}/{})", data.0, data.1));
        self.button3("S", "add scene", self.fmtd.read().unwrap().scns.view.clone()) }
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
