//! Music-making apparatuses.
//!
//! The following devices are provided:
//!
//! - Transport controller
//! - Arranger (clip launcher)
//! - Sequencer (phrase editor)
//! - Plugin (currently LV2 only)
//! - Sampler (currently 16bit samples only)

crate::core::pubmod!{arranger looper mixer plugin sampler sequencer transport}
