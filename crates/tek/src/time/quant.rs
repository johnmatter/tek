use crate::*;

/// Quantization setting for launching clips
#[derive(Debug, Default)] pub struct LaunchSync(AtomicF64);
impl_time_unit!(LaunchSync);
impl LaunchSync {
    pub fn next (&self) -> f64 {
        next_note_length(self.get() as usize) as f64
    }
    pub fn prev (&self) -> f64 {
        prev_note_length(self.get() as usize) as f64
    }
}

/// Quantization setting for notes
#[derive(Debug, Default)] pub struct Quantize(AtomicF64);
impl_time_unit!(Quantize);
impl Quantize {
    pub fn next (&self) -> f64 {
        next_note_length(self.get() as usize) as f64
    }
    pub fn prev (&self) -> f64 {
        prev_note_length(self.get() as usize) as f64
    }
}
