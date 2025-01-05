use crate::*;
use super::*;

pub struct ArrangerVIns<'a> {
    size:   &'a Measure<TuiOut>,
    tracks: &'a Vec<ArrangerTrack>,
}

from!(<'a>|args: &'a ArrangerTui|ArrangerVIns<'a> = Self {
    size:   &args.size,
    tracks: &args.tracks,
});

render!(TuiOut: (self: ArrangerVIns<'a>) => "");

pub struct ArrangerVOuts<'a> {
    size:   &'a Measure<TuiOut>,
    tracks: &'a Vec<ArrangerTrack>,
}

from!(<'a>|args: &'a ArrangerTui|ArrangerVOuts<'a> = Self {
    size:   &args.size,
    tracks: &args.tracks,
});

render!(TuiOut: (self: ArrangerVOuts<'a>) => "");
