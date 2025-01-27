use crate::*;
impl Tek {
    pub(crate) fn w_tracks_area (&self) -> u16 {
        self.w().saturating_sub(2 * self.w_sidebar()) 
    }
    pub(crate) fn w_tracks (&self, editing: bool, bigger: usize) -> u16 {
        self.tracks_sizes(editing, bigger).last().map(|(_, _, _, x)|x as u16).unwrap_or(0)
    }
    pub(crate) fn h_tracks_area (&self) -> u16 {
        self.h().saturating_sub(self.h_inputs() + self.h_outputs() + 10)
    }

    pub fn view_tracks (&self) -> impl Content<TuiOut> + use<'_> {
        let w = (self.size.w() as u16).saturating_sub(2 * self.w_sidebar());
        let data = (self.selected.track().unwrap_or(0), self.tracks().len());
        self.fmtd.write().unwrap().trks.update(Some(data), rewrite!(buf, "{}/{}", data.0, data.1));
        self.row(w, 1, self.button3("t", "track", self.fmtd.read().unwrap().trks.view.clone()),
                       self.per_track(|t, track|self.view_track_header(t, track)),
                       self.button2("T", "add track")) }
    fn view_track_header <'a> (&self, t: usize, track: &'a Track) -> impl Content<TuiOut> + use<'a> {
        let active = self.selected().track() == Some(t+1);
        let name = &track.name;
        let fg = track.color.lightest.rgb;
        let bg = if active { track.color.light.rgb } else { track.color.base.rgb };
        let bg2 = Reset;//if t > 0 { self.tracks()[t - 1].color.base.rgb } else { Reset };
        let bfg = if active { Rgb(255,255,255) } else { Rgb(0,0,0) };
        Self::wrap(bg, fg, Tui::bold(true, Fill::x(Align::nw(name)))) }

    pub(crate) fn per_track <'a, T: Content<TuiOut> + 'a> (
        &'a self, f: impl Fn(usize, &'a Track)->T + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        self.per_track_top(move|index, track|Fill::y(Align::y(f(index, track))))
    }
    pub(crate) fn per_track_top <'a, T: Content<TuiOut> + 'a> (
        &'a self, f: impl Fn(usize, &'a Track)->T + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        let width  = self.w_tracks_area();
        let filter = move|(t, track, x1, x2)|if x2 as u16 >= width {None} else {Some((t, track, x1, x2))};
        let tracks = move||self.tracks_sizes(self.is_editing(), self.editor_w()).map_while(filter);
        Align::x(Tui::bg(Reset, Map::new(tracks, move|(index, track, x1, x2), _|{
            let width   = (x2 - x1) as u16;
            map_east(x1 as u16, width, Fixed::x(width, Tui::fg_bg(
                track.color.lightest.rgb,
                track.color.base.rgb,
                f(index, track)))) }))) }
    fn tracks_sizes <'a> (&'a self, editing: bool, bigger: usize) -> impl TracksSizes<'a> {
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
    const TRACK_SPACING: usize = 0;
}
