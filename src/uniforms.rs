use bytemuck::{Pod, Zeroable};

// keeping this 32 bytes total so wgsl doesnt complain about 16-byte uniform alignment
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, Pod, Zeroable)]
pub struct Uniforms {
    pub time: f32,
    pub dt: f32,
    pub res: [f32; 2],
    pub mouse: [f32; 4],
}
