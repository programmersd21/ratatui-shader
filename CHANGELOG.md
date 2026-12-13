# changelog

all notable changes to `ratatui-shader` live here.

## 0.2.0 - 2026-12-13

### fixed
- failed `map_async` no longer wedges a readback slot forever. slots now move idle -> pending -> ready/failed explicitly and a failed one gets unmapped and reused.
- the validation error scope now covers render pipeline creation too, not just shader module creation, so incompatible pipelines fail as errors instead of sailing past.
- shader compile errors now include the actual naga messages with line numbers counted in your shader (prelude errors say so), instead of wgpu's "go look at get_compilation_info yourself".
- row stride / buffer size math is checked u64 arithmetic and dimensions are validated against the device limits before any texture is created. zero-sized and oversized areas are skipped rather than handing wgpu a texture it rejects.
- a short readback frame used to half-draw and bail mid-cell-row. the blit now checks it has enough bytes up front and leaves the buffer untouched if not.
- examples no longer `.ok()` away terminal draw errors (and poll/read errors), they propagate them.

### added
- software adapter fallback: if no real gpu adapter answers, a fallback (llvmpipe-style) adapter is tried before `NoAdapter`.
- behaviour tests: every preset compiled and drawn on a real device, invalid wgsl and missing `fs_main`, failed reload keeping the old shader, consecutive renders with resizes, zero-area no-op. gpu tests print a skip notice and pass when the machine has no adapter at all.
- unit tests for stride/buffer-size overflow, device limit checks, the slot state machine including failed-map recovery, uniform field offsets, compilation error formatting, and half-block blitting against padded rows.
- ci workflow (fmt, clippy -d warnings, tests, example builds). no public api changes, old code keeps compiling.

## - 2026-12-12

### added
- offscreen `wgpu` pipeline with automatic wgsl prelude and uniform injection (`u.time`, `u.dt`, `u.res`, `u.mouse`).
- 2-slot double-buffered staging ring with 256-byte row alignment for stall-free 60 fps readback.
- `ShaderCanvas` (`StatefulWidget`) blitting sub-pixels into 24-bit half-block (`▀`) cells.
- runtime shader hot-reloading via `ShaderState::reload`.
- built-in presets (`PLASMA`, `RAYMARCH`, `WAVE`) and runnable examples (`plasma`, `wave`, `overlay`).
