# ratatui-shader

renders wgsl fragment shaders offscreen with wgpu and blits them into ratatui using 24-bit half-block (`▀`) cells. targets ratatui 0.30 and rust 1.88+.

![demo](assets/demo.gif?v=2)

[docs](https://docs.rs/ratatui-shader) · [repo](https://github.com/programmersd21/ratatui-shader)

## usage

```toml
[dependencies]
ratatui-shader = "0.1.0"
```

```rust
use ratatui_shader::presets::PLASMA;
use ratatui_shader::{ShaderCanvas, ShaderState};

let mut shader = ShaderState::new(PLASMA)?;
shader.update(elapsed_seconds, delta_seconds);
frame.render_stateful_widget(ShaderCanvas::new(), frame.area(), &mut shader);
```

`ShaderState` holds the wgpu device and uniforms. `ShaderCanvas` writes the frame into the ratatui buffer. call `ShaderState::reload` if you want to hot-swap shaders at runtime.

## shaders

built-in presets: `PLASMA`, `RAYMARCH`, and `WAVE`.

to write your own, just define `fs_main(uv: vec2<f32>) -> vec4<f32>`—the vertex triangle and uniform bindings get injected automatically. you get `u.time`, `u.dt`, `u.res`, and `u.mouse` out of the box.

## examples

```bash
cargo run --example plasma
cargo run --example wave
cargo run --example overlay
```

in `overlay`, hit `1`, `2`, or `3` to swap shaders, and `q` or `esc` to quit.

## requirements

- rust 1.88+
- a terminal that supports truecolor (ghostty, kitty, wezterm, alacritty, etc.)
- a gpu/backend wgpu can talk to (vulkan, metal, dx12, or llvmpipe)

## dev

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

## contributing & security

check [CONTRIBUTING.md](CONTRIBUTING.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), and [SECURITY.md](SECURITY.md).

## license

dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
