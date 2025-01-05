use crate::*;
use super::*;

pub struct ArrangerVHead<'a> {
    scenes_w: u16,
    timebase: &'a Arc<Timebase>,
    current:  &'a Arc<Moment>,
    tracks:   &'a [ArrangerTrack],
}

from!(<'a>|state: &'a ArrangerTui|ArrangerVHead<'a> = Self { // A
    tracks:   &state.tracks,
    timebase: state.clock().timebase(),
    current:  &state.clock().playhead,
    scenes_w: SCENES_W_OFFSET + ArrangerScene::longest_name(&state.scenes) as u16,
});

render!(TuiOut: (self: ArrangerVHead<'a>) => {
    fn row <T: Content<TuiOut>> (color: ItemPalette, field: T) -> impl Content<TuiOut> {
        row!(Tui::fg(color.light.rgb, "▎"), Tui::fg(color.lightest.rgb, field))
    }
    Some(Push::x(self.scenes_w,
        Map(||ArrangerTrack::with_widths(self.tracks), |(_, track, x1, x2), i| {
            let (w, h) = (ArrangerTrack::MIN_WIDTH.max(x2 - x1), HEADER_H);
            let color  = track.color();
            let input  = Self::format_input(track);
            let output = Self::format_output(track);
            Tui::bg(color.base.rgb, Min::xy(w as u16, h, Fixed::xy(w as u16, 5, col!(
                row(color, Self::format_name(track, w)),
                row(color, Self::format_input(track).ok()),
                row(color, Self::format_output(track).ok()),
                row(color, Self::format_elapsed(track, self.timebase)),
                row(color, Self::format_until_next(track, self.current)),
            ))))
        })
    ))
});

impl ArrangerVHead<'_> {
    /// name and width of track
    fn format_name (track: &ArrangerTrack, _w: usize) -> impl Content<TuiOut> {
        let name = track.name().read().unwrap().clone();
        Tui::bold(true, Tui::fg(track.color.lightest.rgb, name))
    }
    /// input port
    fn format_input (track: &ArrangerTrack) -> Usually<impl Content<TuiOut>> {
        Ok(format!(">{}", track.player.midi_ins().first().map(|port|port.short_name())
            .transpose()?.unwrap_or("?".into())))
    }
    /// output port
    fn format_output (track: &ArrangerTrack) -> Usually<impl Content<TuiOut>> {
        Ok(format!("<{}", track.player.midi_outs().first().map(|port|port.short_name())
            .transpose()?.unwrap_or("?".into())))
    }
    /// beats elapsed
    fn format_elapsed (track: &ArrangerTrack, timebase: &Arc<Timebase>) -> impl Content<TuiOut> {
        let mut result = String::new();
        if let Some((_, Some(phrase))) = track.player.play_phrase().as_ref() {
            let length  = phrase.read().unwrap().length;
            let elapsed = track.player.pulses_since_start().unwrap();
            let elapsed = timebase.format_beats_1_short(
                (elapsed as usize % length) as f64
            );
            result = format!("+{elapsed:>}")
        }
        result
    }
    /// beats until switchover
    fn format_until_next (track: &ArrangerTrack, current: &Arc<Moment>)
        -> Option<impl Content<TuiOut>>
    {
        let timebase = &current.timebase;
        let mut result = String::new();
        if let Some((t, _)) = track.player.next_phrase().as_ref() {
            let target  = t.pulse.get();
            let current = current.pulse.get();
            if target > current {
                let remaining = target - current;
                result = format!("-{:>}", timebase.format_beats_0_short(remaining))
            }
        }
        Some(result)
    }
}
