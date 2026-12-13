use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::StatefulWidget;
use ratatui_shader::presets::{PLASMA, RAYMARCH, WAVE};
use ratatui_shader::{ShaderCanvas, ShaderError, ShaderState};
use std::time::Duration;

const SOLID_RED: &str =
    "fn fs_main(uv: vec2<f32>) -> vec4<f32> { return vec4(1.0, 0.0, 0.0, 1.0); }";
const SOLID_GREEN: &str =
    "fn fs_main(uv: vec2<f32>) -> vec4<f32> { return vec4(0.0, 1.0, 0.0, 1.0); }";

// no gpu adapter on this box (headless runner, whatever) means the gpu paths below
// simply cannot run, say so out loud instead of quietly passing untested
fn try_new(wgsl: &str) -> Option<ShaderState> {
    match ShaderState::new(wgsl) {
        Ok(state) => Some(state),
        Err(ShaderError::NoAdapter) => {
            eprintln!("skipping gpu test: no wgpu adapter available on this machine");
            None
        }
        Err(e) => panic!("unexpected shader error: {e}"),
    }
}

fn render(state: &mut ShaderState, buf: &mut Buffer, area: Rect) {
    state.update(0.5, 0.016);
    ShaderCanvas::new().render(area, buf, state);
}

// the readback is double-buffered so the picture lands a frame or two late,
// keep rendering until it shows up, with a hard cap so a wedged readback fails loudly
fn settle_solid(state: &mut ShaderState, area: Rect, rgb: (u8, u8, u8)) -> Buffer {
    let mut buf = Buffer::empty(area);
    for _ in 0..120 {
        render(state, &mut buf, area);
        let done = (0..area.width).all(|x| {
            (0..area.height).all(|y| {
                let cell = &buf[(x, y)];
                cell.symbol() == "▀" && cell.fg == Color::Rgb(rgb.0, rgb.1, rgb.2)
            })
        });
        if done {
            return buf;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    panic!("frame never settled to solid {rgb:?}");
}

#[test]
fn presets_compile_and_draw() {
    for (name, src) in [("plasma", PLASMA), ("raymarch", RAYMARCH), ("wave", WAVE)] {
        let Some(mut state) = try_new(src) else {
            return;
        };
        let area = Rect::new(0, 0, 8, 4);
        let mut buf = Buffer::empty(area);
        let mut drew = false;
        for _ in 0..120 {
            render(&mut state, &mut buf, area);
            drew = (0..area.width).all(|x| (0..area.height).all(|y| buf[(x, y)].symbol() == "▀"));
            if drew {
                break;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(drew, "{name} preset never drew a frame");
    }
}

#[test]
fn invalid_wgsl_is_an_error_with_a_message() {
    for src in [
        "this is not wgsl at all",
        "fn other() {}", // no fs_main, prelude calls it and finds nothing
        "fn fs_main(uv: vec2<f32>) -> vec4<f32> { return vec4(uv.x) }", // wrong arity
    ] {
        match ShaderState::new(src) {
            Ok(_) => panic!("invalid shader compiled fine: {src}"),
            Err(ShaderError::NoAdapter) => {
                eprintln!("skipping gpu test: no wgpu adapter available on this machine");
                return;
            }
            Err(ShaderError::Wgsl(msg)) => {
                assert!(!msg.trim().is_empty(), "empty error for: {src}")
            }
            Err(e) => panic!("wrong error kind for {src:?}: {e}"),
        }
    }
}

#[test]
fn consecutive_renders_and_resizes_stay_correct() {
    let Some(mut state) = try_new(SOLID_RED) else {
        return;
    };

    settle_solid(&mut state, Rect::new(0, 0, 8, 4), (255, 0, 0));
    // shrink then grow again: each resize throws the ring away mid-flight
    settle_solid(&mut state, Rect::new(0, 0, 4, 2), (255, 0, 0));
    settle_solid(&mut state, Rect::new(0, 0, 8, 4), (255, 0, 0));
}

#[test]
fn reload_swaps_shader_and_failed_reload_keeps_the_old_one() {
    let Some(mut state) = try_new(SOLID_RED) else {
        return;
    };
    settle_solid(&mut state, Rect::new(0, 0, 8, 4), (255, 0, 0));

    state
        .reload(SOLID_GREEN)
        .expect("green shader should compile");
    settle_solid(&mut state, Rect::new(0, 0, 8, 4), (0, 255, 0));

    // a typo while hot-editing should not blank the terminal
    match state.reload("garbage, definitely garbage") {
        Err(ShaderError::Wgsl(_)) => {}
        other => panic!("expected Wgsl error from bad reload, got {other:?}"),
    }
    settle_solid(&mut state, Rect::new(0, 0, 8, 4), (0, 255, 0));
}

#[test]
fn zero_area_render_is_a_noop() {
    let Some(mut state) = try_new(SOLID_RED) else {
        return;
    };
    let mut buf = Buffer::empty(Rect::new(0, 0, 0, 0));
    // terminals fire 0x0 frames during splits, this must not try to make a 0x0 texture
    ShaderCanvas::new().render(Rect::new(0, 0, 0, 0), &mut buf, &mut state);
}
