use ratatui_shader::Uniforms;
use ratatui_shader::presets::{PLASMA, RAYMARCH, WAVE};

#[test]
fn uniforms_match_wgsl_alignment() {
    // wgsl uniform buffers require 16-byte alignment; 32 bytes keeps vec4 at offset 16
    // i stared at this until the numbers started making sense, then cried a little
    assert_eq!(std::mem::size_of::<Uniforms>(), 32);
    assert_eq!(std::mem::align_of::<Uniforms>(), 4);
}

#[test]
fn presets_define_fs_main_entrypoint() {
    let prelude = include_str!("../src/prelude.wgsl");
    assert!(prelude.contains("fn vs_main"));
    assert!(prelude.contains("fn fs_entry"));

    for (name, src) in [("plasma", PLASMA), ("raymarch", RAYMARCH), ("wave", WAVE)] {
        assert!(
            src.contains("fn fs_main(uv: vec2<f32>) -> vec4<f32>"),
            "{name} preset is missing expected fs_main signature"
        );
    }
}
