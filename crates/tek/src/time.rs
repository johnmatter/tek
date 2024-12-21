pub(crate) mod clock;    pub(crate) use clock::*;
pub(crate) mod moment;   pub(crate) use moment::*;
pub(crate) mod perf;     pub(crate) use perf::*;
pub(crate) mod pulse;    pub(crate) use pulse::*;
pub(crate) mod sr;       pub(crate) use sr::*;
pub(crate) mod unit;     pub(crate) use unit::*;

//#[cfg(test)]
//mod test {
    //use super::*;
    //#[test]
    //fn test_samples_to_ticks () {
        //let ticks = Ticks(12.3).between_samples(0, 100).collect::<Vec<_>>();
        //println!("{ticks:?}");
    //}
//}
