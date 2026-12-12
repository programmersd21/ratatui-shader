mod error;
mod gpu;
mod readback;
mod uniforms;
mod widget;

// presets are opt-in so you dont pay for shaders you never asked for
#[cfg(feature = "presets")]
pub mod presets;

// the three things mere mortals actually need from this crate
pub use error::ShaderError;
pub use uniforms::Uniforms;
pub use widget::{ShaderCanvas, ShaderState};
