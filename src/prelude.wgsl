struct Uniforms {
    time: f32,
    dt: f32,
    res: vec2<f32>,
    mouse: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u: Uniforms;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

// drawing one giant triangle covering [-1, 1] so i dont have to allocate a vertex buffer
@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> VsOut {
    var p = array<vec2<f32>, 3>(
        vec2(-1.0, -3.0),
        vec2( 3.0,  1.0),
        vec2(-1.0,  1.0),
    );
    var out: VsOut;
    out.pos = vec4(p[i], 0.0, 1.0);
    // flipping y so (0,0) is top-left like terminal coordinates
    out.uv = vec2(out.pos.x * 0.5 + 0.5, 0.5 - out.pos.y * 0.5);
    return out;
}

// user shader just needs to define fs_main(uv) and return rgba
@fragment
fn fs_entry(in: VsOut) -> @location(0) vec4<f32> {
    return fs_main(in.uv);
}
