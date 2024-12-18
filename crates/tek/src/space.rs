pub(crate) mod coord;     pub(crate) use coord::*;
pub(crate) mod size;      pub(crate) use size::*;
pub(crate) mod area;      pub(crate) use area::*;
pub(crate) mod direction; pub(crate) use direction::*;

// TODO: return impl Point and impl Size instead of [N;x]
// to disambiguate between usage of 2-"tuple"s
