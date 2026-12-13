use bytemuck::{Pod, Zeroable};

// keeping this 32 bytes total so wgsl doesnt complain about 16-byte uniform alignment
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, Pod, Zeroable)]
pub struct Uniforms {
    /// seconds, whatever the caller passes to `ShaderState::update`
    pub time: f32,
    /// seconds since the previous frame, again caller supplied via `update`
    pub dt: f32,
    /// render size in pixels: (cols, rows * 2) since each cell stacks two pixels
    pub res: [f32; 2],
    /// free-form caller data via `ShaderState::set_mouse`, untouched by the crate.
    /// the examples never set it so it just sits at zeros, wire up mouse events
    /// yourself if your shader wants them
    pub mouse: [f32; 4],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniform_layout_matches_the_wgsl_struct() {
        // prelude.wgsl lays these out as time@0 dt@4 res(vec2)@8 mouse(vec4)@16, 32 bytes total.
        // if someone adds a field and shifts mouse off offset 16 the shader reads garbage time
        // values and nothing anywhere complains, which is exactly how this test earns its keep
        assert_eq!(std::mem::size_of::<Uniforms>(), 32);
        assert_eq!(std::mem::offset_of!(Uniforms, time), 0);
        assert_eq!(std::mem::offset_of!(Uniforms, dt), 4);
        assert_eq!(std::mem::offset_of!(Uniforms, res), 8);
        assert_eq!(std::mem::offset_of!(Uniforms, mouse), 16);
    }
}
