use crate::*;
const HEADER_H: u16 = 3;
fn track_widths (tracks: &[ArrangerTrack]) -> Vec<(usize, usize)> {
    let mut widths = vec![];
    let mut total = 0;
    for track in tracks.iter() {
        let width = track.width;
        widths.push((width, total));
        total += width;
    }
    widths.push((0, total));
    widths
}
fn tracks_with_widths (tracks: &[ArrangerTrack])
    -> impl Iterator<Item = (usize, &ArrangerTrack, usize, usize)>
{
    let mut x = 0;
    tracks.iter().enumerate().map(move |(index, track)|{
        let data = (index, track, x, x + track.width);
        x += track.width;
        data
    })
}
pub struct ArrangerVHead<'a> {
    scenes_w: u16,
    timebase: &'a Arc<Timebase>,
    current:  &'a Arc<Moment>,
    tracks:   &'a [ArrangerTrack],
}
from!(<'a>|state: &'a ArrangerTui|ArrangerVHead<'a> = Self { // A
    tracks:   state.tracks(),
    timebase: state.clock().timebase(),
    current:  &state.clock().playhead,
    scenes_w: 3 + ArrangerScene::longest_name(state.scenes()) as u16,
});
render!(<Tui>|self: ArrangerVHead<'a>|Tui::push_x(self.scenes_w, row!(
    (_, track, x1, x2) in tracks_with_widths(self.tracks) => {
        let (w, h) = (x2 - x1, HEADER_H);
        let color = track.color();
        Tui::bg(color.base.rgb, Tui::min_xy(w as u16, h, Fixed::wh(w as u16, 5, col!([
            row!(![Tui::fg(color.light.rgb, "▎"), Self::format_name(track, w)]),
            row!(![Tui::fg(color.light.rgb, "▎"), Self::format_input(track)?]),
            row!(![Tui::fg(color.light.rgb, "▎"), Self::format_output(track)?]),
            row!(![Tui::fg(color.light.rgb, "▎"), Self::format_elapsed(track, &self.timebase)]),
            row!(![Tui::fg(color.light.rgb, "▎"), Self::format_until_next(track, &self.current)]),
        ]))))
    }
)));
impl<'a> ArrangerVHead<'a> {
    /// name and width of track
    fn format_name (track: &ArrangerTrack, w: usize) -> impl Render<Tui> {
        let name  = track.name().read().unwrap();
        let max_w = w.saturating_sub(1).min(name.len()).max(2);
        let name  = String::from(&name[0..max_w]);
        Tui::bold(true, Tui::fg(track.color.lightest.rgb, name));
    }
    /// input port
    fn format_input (track: &ArrangerTrack) -> Usually<impl Render<Tui>> {
        Ok(format!(">{}", track.player.midi_ins().get(0).map(|port|port.short_name())
            .transpose()?.unwrap_or("?".into())))
    }
    /// output port
    fn format_output (track: &ArrangerTrack) -> Usually<impl Render<Tui>> {
        Ok(format!("<{}", track.player.midi_outs().get(0).map(|port|port.short_name())
            .transpose()?.unwrap_or("?".into())))
    }
    /// beats elapsed
    fn format_elapsed (track: &ArrangerTrack, timebase: &Arc<Timebase>) -> impl Render<Tui> {
        if let Some((_, Some(phrase))) = track.player.play_phrase().as_ref() {
            let length  = phrase.read().unwrap().length;
            let elapsed = track.player.pulses_since_start().unwrap();
            let elapsed = timebase.format_beats_1_short(
                (elapsed as usize % length) as f64
            );
            format!("+{elapsed:>}")
        } else {
            String::new()
        }
    }
    /// beats until switchover
    fn format_until_next (track: &ArrangerTrack, current: &Arc<Moment>)
        -> Option<impl Render<Tui>>
    {
        let timebase = &current.timebase;
        track.player.next_phrase().as_ref().map(|(t, _)|{
            let target  = t.pulse.get();
            let current = current.pulse.get();
            if target > current {
                let remaining = target - current;
                format!("-{:>}", timebase.format_beats_0_short(remaining))
            } else {
                String::new()
            }
        })
    }
}
pub struct ArrangerVColSep {
    cols: Vec<(usize, usize)>,
    scenes_w: u16,
    sep_fg: Color,
}
from!(|state:&ArrangerTui|ArrangerVColSep = Self {
    cols:     track_widths(state.tracks()),
    scenes_w: 3 + ArrangerScene::longest_name(state.scenes()) as u16,
    sep_fg:   TuiTheme::separator_fg(false),
});
render!(<Tui>|self: ArrangerVColSep|render(move|to: &mut TuiOutput|{
    let style = Some(Style::default().fg(self.sep_fg));
    Ok(for x in self.cols.iter().map(|col|col.1) {
        let x = self.scenes_w + to.area().x() + x as u16;
        for y in to.area().y()..to.area().y2() {
            to.blit(&"▎", x, y, style);
        }
    })
}));
pub struct ArrangerVRowSep {
    rows: Vec<(usize, usize)>,
    sep_fg: Color,
}
from!(|args:(&ArrangerTui, usize)|ArrangerVRowSep = Self {
    rows:   ArrangerScene::ppqs(args.0.scenes(), args.1),
    sep_fg: TuiTheme::separator_fg(false),
});
render!(<Tui>|self: ArrangerVRowSep|render(move|to: &mut TuiOutput|{
    Ok(for y in self.rows.iter().map(|row|row.1) {
        let y = to.area().y() + (y / PPQ) as u16 + 1;
        if y >= to.buffer.area.height { break }
        for x in to.area().x()..to.area().x2().saturating_sub(2) {
            if x < to.buffer.area.x && y < to.buffer.area.y {
                let cell = to.buffer.get_mut(x, y);
                cell.modifier = Modifier::UNDERLINED;
                cell.underline_color = self.sep_fg;
            }
        }
    })
}));
pub struct ArrangerVCursor {
    cols:     Vec<(usize, usize)>,
    rows:     Vec<(usize, usize)>,
    selected: ArrangerSelection,
    scenes_w: u16,
}
from!(|args:(&ArrangerTui, usize)|ArrangerVCursor = Self {
    cols:     track_widths(args.0.tracks()),
    rows:     ArrangerScene::ppqs(args.0.scenes(), args.1),
    selected: args.0.selected(),
    scenes_w: 3 + ArrangerScene::longest_name(args.0.scenes()) as u16,
});
render!(<Tui>|self: ArrangerVCursor|render(move|to: &mut TuiOutput|{
    let area     = to.area();
    let focused  = true;
    let selected = self.selected;
    let get_track_area = |t: usize| [
        self.scenes_w + area.x() + self.cols[t].1 as u16,
        area.y(),
        self.cols[t].0 as u16,
        area.h(),
    ];
    let get_scene_area = |s: usize| [
        area.x(),
        HEADER_H + area.y() + (self.rows[s].1 / PPQ) as u16,
        area.w(),
        (self.rows[s].0 / PPQ) as u16
    ];
    let get_clip_area = |t: usize, s: usize| [
        self.scenes_w + area.x() + self.cols[t].1 as u16,
        HEADER_H + area.y() + (self.rows[s].1/PPQ) as u16,
        self.cols[t].0 as u16,
        (self.rows[s].0 / PPQ) as u16
    ];
    let mut track_area: Option<[u16;4]> = None;
    let mut scene_area: Option<[u16;4]> = None;
    let mut clip_area:  Option<[u16;4]> = None;
    let area = match selected {
        ArrangerSelection::Mix => area,
        ArrangerSelection::Track(t) => {
            track_area = Some(get_track_area(t));
            area
        },
        ArrangerSelection::Scene(s) => {
            scene_area = Some(get_scene_area(s));
            area
        },
        ArrangerSelection::Clip(t, s) => {
            track_area = Some(get_track_area(t));
            scene_area = Some(get_scene_area(s));
            clip_area  = Some(get_clip_area(t, s));
            area
        },
    };
    let bg = Color::Rgb(0, 255, 0);
    if let Some([x, y, width, height]) = track_area {
        to.fill_fg([x,         y, 1, height], bg);
        to.fill_fg([x + width, y, 1, height], bg);
    }
    if let Some([_, y, _, height]) = scene_area {
        to.fill_ul([area.x(), y - 1,          area.w(), 1], bg);
        to.fill_ul([area.x(), y + height - 1, area.w(), 1], bg);
    }
    Ok(if focused {
        to.render_in(if let Some(clip_area) = clip_area { clip_area }
        else if let Some(track_area) = track_area { track_area.clip_h(HEADER_H) }
        else if let Some(scene_area) = scene_area { scene_area.clip_w(self.scenes_w) }
        else { area.clip_w(self.scenes_w).clip_h(HEADER_H) }, &CORNERS)?
    })
}));

pub struct ArrangerVBody<'a> {
    size:     &'a Measure<Tui>,
    scenes:   &'a Vec<ArrangerScene>,
    tracks:   &'a Vec<ArrangerTrack>,
    rows:     Vec<(usize, usize)>,
}
from!(<'a>|args:(&'a ArrangerTui, usize)|ArrangerVBody<'a> = Self {
    size:     &args.0.size,
    scenes:   &args.0.scenes,
    tracks:   &args.0.tracks,
    rows:     ArrangerScene::ppqs(args.0.scenes(), args.1),
});
render!(<Tui>|self: ArrangerVBody<'a>|Fixed::h(
    (self.size.h() as u16).saturating_sub(HEADER_H),
    col!((scene, pulses) in self.scenes.iter().zip(self.rows.iter().map(|row|row.0)) => {
        let height = 1.max((pulses / PPQ) as u16);
        let playing = scene.is_playing(self.tracks);
        Fixed::h(height, row!([
            Self::format_play(playing),
            Tui::bold(true, scene.name.read().unwrap().as_str()),
            row!((index, _, x1, x2) in tracks_with_widths(self.tracks) => {
                Self::format_clip(&self.tracks, &scene, index, (x2 - x1) as u16, height)
            })])
        )
    })
));
impl<'a> ArrangerVBody<'a> {
    fn format_play (playing: bool) -> &'static str {
        if playing { "▶ " } else { "  " }
    }
    fn format_clip (tracks: &'a [ArrangerTrack], scene: &'a ArrangerScene, i: usize, w: u16, h: u16)
        -> impl Render<Tui> + use<'a>
    {
        Fixed::wh(w, h, Layers::new(move |add|{
            let mut bg = TuiTheme::border_bg();
            match (tracks.get(i), scene.clips.get(i)) {
                (Some(track), Some(Some(phrase))) => {
                    let name = &(phrase as &Arc<RwLock<Phrase>>).read().unwrap().name;
                    let name = format!("{}", name);
                    let max_w = name.len().min((w as usize).saturating_sub(2));
                    let color = phrase.read().unwrap().color;
                    bg = color.dark.rgb;
                    if let Some((_, Some(ref playing))) = track.player.play_phrase() {
                        if *playing.read().unwrap() == *phrase.read().unwrap() {
                            bg = color.light.rgb
                        }
                    };
                    add(&Fixed::w(w as u16, Tui::push_x(1, &name.as_str()[0..max_w])))?;
                },
                _ => {}
            };
            //add(&Background(bg))
            Ok(())
        }))
    }
}
