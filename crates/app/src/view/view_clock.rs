use crate::*;
impl Tek {
    fn update_clock (&self) {
        ViewCache::update_clock(&self.view_cache, self.clock(), self.size.w() > 80)
    }
    pub(crate) fn view_transport (&self) -> impl Content<TuiOut> + use<'_> {
        self.update_clock();
        let cache = self.view_cache.read().unwrap();
        view_transport(
            self.clock.is_rolling(),
            cache.bpm.view.clone(),
            cache.beat.view.clone(),
            cache.time.view.clone(),
        )
    }
    pub(crate) fn view_status (&self) -> impl Content<TuiOut> + use<'_> {
        self.update_clock();
        let cache = self.view_cache.read().unwrap();
        view_status(
            self.selected.describe(&self.tracks, &self.scenes),
            cache.sr.view.clone(),
            cache.buf.view.clone(),
            cache.lat.view.clone(),
        )
    }
}

fn view_transport (
    play: bool,
    bpm:  Arc<RwLock<String>>,
    beat: Arc<RwLock<String>>,
    time: Arc<RwLock<String>>,
) -> impl Content<TuiOut> {
    let theme = ItemPalette::G[96];
    Tui::bg(Black, row!(Bsp::a(
        Fill::xy(Align::w(button_play_pause(play))),
        Fill::xy(Align::e(row!(
            FieldH(theme, "BPM",  bpm),
            FieldH(theme, "Beat", beat),
            FieldH(theme, "Time", time),
        )))
    )))
}

fn view_status (
    sel: Arc<str>,
    sr:  Arc<RwLock<String>>,
    buf: Arc<RwLock<String>>,
    lat: Arc<RwLock<String>>,
) -> impl Content<TuiOut> {
    let theme = ItemPalette::G[96];
    Tui::bg(Black, row!(Bsp::a(
        Fill::xy(Align::w(FieldH(theme, "Selected", sel))),
        Fill::xy(Align::e(row!(
            FieldH(theme, "SR",  sr),
            FieldH(theme, "Buf", buf),
            FieldH(theme, "Lat", lat),
        )))
    )))
}

fn button_play_pause (playing: bool) -> impl Content<TuiOut> {
    let compact = true;//self.is_editing();
    Tui::bg(
        if playing{Rgb(0,128,0)}else{Rgb(128,64,0)},
        Either::new(compact,
            Thunk::new(move||Fixed::x(9, Either::new(playing,
                Tui::fg(Rgb(0, 255, 0),   " PLAYING "),
                Tui::fg(Rgb(255, 128, 0), " STOPPED ")))
            ),
            Thunk::new(move||Fixed::x(5, Either::new(playing,
                Tui::fg(Rgb(0, 255, 0),   Bsp::s(" 🭍🭑🬽 ", " 🭞🭜🭘 ",)),
                Tui::fg(Rgb(255, 128, 0), Bsp::s(" ▗▄▖ ", " ▝▀▘ ",))))
            )
        )
    )
}

#[cfg(test)] mod test {
    use super::*;
    #[test] fn test_view_clock () {
        let _ = button_play_pause(true);
        let mut app = Tek::default();
        let _ = app.view_transport();
        let _ = app.view_status();
        let _ = app.update_clock();
    }
}
