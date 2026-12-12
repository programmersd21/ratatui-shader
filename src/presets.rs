// all the demoscene tricks live here as plain strings so swapping shaders doesn't
// require waking up the gpu code again (it gets enough sleep as it is)
pub const PLASMA: &str = include_str!("../shaders/plasma.wgsl");
pub const RAYMARCH: &str = include_str!("../shaders/raymarch.wgsl");
pub const WAVE: &str = include_str!("../shaders/wave.wgsl");
