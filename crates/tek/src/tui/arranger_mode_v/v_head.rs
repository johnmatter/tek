use crate::*;
use super::*;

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
    scenes_w: SCENES_W_OFFSET + ArrangerScene::longest_name(state.scenes()) as u16,
});

render!(<Tui>|self: ArrangerVHead<'a>|Tui::push_x(self.scenes_w, row!(
    (_, track, x1, x2) in ArrangerTrack::with_widths(self.tracks) => {
        let (w, h) = (ArrangerTrack::MIN_WIDTH.max(x2 - x1), HEADER_H);
        let color = track.color();
        fn row <T: Render<Tui>> (color: ItemPalette, field: &T) -> impl Render<Tui> + use<'_, T> {
            row!([
                Tui::fg(color.light.rgb, "▎"),
                Tui::fg(color.lightest.rgb, field)
            ])
        }
        Tui::bg(color.base.rgb, Tui::min_xy(w as u16, h, Fixed::wh(w as u16, 5, col!([
            row(color, &Self::format_name(track, w)),
            row(color, &Self::format_input(track)?),
            row(color, &Self::format_output(track)?),
            row(color, &Self::format_elapsed(track, &self.timebase)),
            row(color, &Self::format_until_next(track, &self.current)),
        ]))))
    }
)));

impl<'a> ArrangerVHead<'a> {
    /// name and width of track
    fn format_name (track: &ArrangerTrack, w: usize) -> impl Render<Tui> {
        let name = track.name().read().unwrap().clone();
        Tui::bold(true, Tui::fg(track.color.lightest.rgb, name))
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
        -> Option<impl Render<Tui>>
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
