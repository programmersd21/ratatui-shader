//! offscreen wgpu wgsl fragment shaders blitted into ratatui as truecolor half-blocks.
//!
//! you hand [`ShaderState::new`] a fragment shader, render [`ShaderCanvas`] like any
//! other widget, and it draws on the gpu, reads the frame back asynchronously, and
//! packs pairs of pixels into `▀` cells (top pixel as foreground, bottom as background).
//!
//! # shader contract
//!
//! your wgsl only defines one function, the rest is injected:
//!
//! ```wgsl
//! fn fs_main(uv: vec2<f32>) -> vec4<f32> { /* ... */ }
//! ```
//!
//! - `uv` runs `0.0..1.0` across the area with `(0, 0)` at the top-left, like terminal coords
//! - `u.time` / `u.dt` are whatever you pass to [`ShaderState::update`] (seconds in the examples)
//! - `u.res` is the pixel size `(width, height * 2)`, height is doubled for the half-blocks
//! - `u.mouse` is free-form caller data via [`ShaderState::set_mouse`], the crate never touches it
//!
//! needs a wgpu adapter (vulkan/metal/dx12, or the software fallback if you have none).
//! areas bigger than the device limits are skipped silently since a widget render
//! cannot return an error, everything smaller than that just works.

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
