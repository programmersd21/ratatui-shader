# changelog

all notable changes to `ratatui-shader` live here.

## - 2026-12-12

### added
- offscreen `wgpu` pipeline with automatic wgsl prelude and uniform injection (`u.time`, `u.dt`, `u.res`, `u.mouse`).
- 2-slot double-buffered staging ring with 256-byte row alignment for stall-free 60 fps readback.
- `ShaderCanvas` (`StatefulWidget`) blitting sub-pixels into 24-bit half-block (`▀`) cells.
- runtime shader hot-reloading via `ShaderState::reload`.
- built-in presets (`PLASMA`, `RAYMARCH`, `WAVE`) and runnable examples (`plasma`, `wave`, `overlay`).
