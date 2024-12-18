pub(crate) mod bpm;      pub(crate) use bpm::*;
pub(crate) mod clock;    pub(crate) use clock::*;
pub(crate) mod moment;   pub(crate) use moment::*;
pub(crate) mod perf;     pub(crate) use perf::*;
pub(crate) mod ppq;      pub(crate) use ppq::*;
pub(crate) mod quant;    pub(crate) use quant::*;
pub(crate) mod sr;       pub(crate) use sr::*;
pub(crate) mod timebase; pub(crate) use timebase::*;
pub(crate) mod unit;     pub(crate) use unit::*;
pub(crate) mod usec;     pub(crate) use usec::*;

/// (pulses, name), assuming 96 PPQ
pub const NOTE_DURATIONS: [(usize, &str);26] = [
    (1,    "1/384"),
    (2,    "1/192"),
    (3,    "1/128"),
    (4,    "1/96"),
    (6,    "1/64"),
    (8,    "1/48"),
    (12,   "1/32"),
    (16,   "1/24"),
    (24,   "1/16"),
    (32,   "1/12"),
    (48,   "1/8"),
    (64,   "1/6"),
    (96,   "1/4"),
    (128,  "1/3"),
    (192,  "1/2"),
    (256,  "2/3"),
    (384,  "1/1"),
    (512,  "4/3"),
    (576,  "3/2"),
    (768,  "2/1"),
    (1152, "3/1"),
    (1536, "4/1"),
    (2304, "6/1"),
    (3072, "8/1"),
    (3456, "9/1"),
    (6144, "16/1"),
];

/// Returns the next shorter length
pub fn prev_note_length (pulses: usize) -> usize {
    for i in 1..=16 { let length = NOTE_DURATIONS[16-i].0; if length < pulses { return length } }
    pulses
}
/// Returns the next longer length
pub fn next_note_length (pulses: usize) -> usize {
    for (length, _) in &NOTE_DURATIONS { if *length > pulses { return *length } }
    pulses
}
pub fn pulses_to_name (pulses: usize) -> &'static str {
    for (length, name) in &NOTE_DURATIONS { if *length == pulses { return name } }
    ""
}

//#[cfg(test)]
//mod test {
    //use super::*;
    //#[test]
    //fn test_samples_to_ticks () {
        //let ticks = Ticks(12.3).between_samples(0, 100).collect::<Vec<_>>();
        //println!("{ticks:?}");
    //}
//}
