use crate::*;
use super::*;

pub struct ArrangerVIns<'a> {
    size:   &'a Measure<TuiOut>,
    tracks: &'a Vec<ArrangerTrack>,
    scenes_w: u16,
}
impl ArrangerVIns<'_> {
    /// input port
    fn format_input (track: &ArrangerTrack) -> Usually<impl Content<TuiOut>> {
        Ok(format!(">{}", track.player.midi_ins().first().map(|port|port.short_name())
            .transpose()?.unwrap_or("?".into())))
    }
}

from!(<'a>|args: &'a Arranger|ArrangerVIns<'a> = Self {
    size:   &args.size,
    tracks: &args.tracks,
    scenes_w: SCENES_W_OFFSET + ArrangerScene::longest_name(&args.scenes) as u16,
});

render!(TuiOut: (self: ArrangerVIns<'a>) => {
});

pub struct ArrangerVOuts<'a> {
    size:   &'a Measure<TuiOut>,
    tracks: &'a Vec<ArrangerTrack>,
    scenes_w: u16,
}
impl ArrangerVOuts<'_> {
}

from!(<'a>|args: &'a Arranger|ArrangerVOuts<'a> = Self {
    size:   &args.size,
    tracks: &args.tracks,
    scenes_w: SCENES_W_OFFSET + ArrangerScene::longest_name(&args.scenes) as u16,
});

render!(TuiOut: (self: ArrangerVOuts<'a>) => {
});
