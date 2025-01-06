use crate::*;
use super::*;

pub struct ArrangerVIns<'a> {
    size:   &'a Measure<TuiOut>,
    tracks: &'a Vec<ArrangerTrack>,
}

from!(<'a>|args: &'a Arranger|ArrangerVIns<'a> = Self {
    size:   &args.size,
    tracks: &args.tracks,
});

render!(TuiOut: (self: ArrangerVIns<'a>) => "");

pub struct ArrangerVOuts<'a> {
    size:   &'a Measure<TuiOut>,
    tracks: &'a Vec<ArrangerTrack>,
}

from!(<'a>|args: &'a Arranger|ArrangerVOuts<'a> = Self {
    size:   &args.size,
    tracks: &args.tracks,
});

render!(TuiOut: (self: ArrangerVOuts<'a>) => "");
