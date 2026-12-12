// glowing neon ribbons, with glow from 1/(d + eps) and tone mapping
// the old version divided by max(d, 0.004) and clipped to flat white bars, oops
// ribbon layout borrowed from the classic swaying-ribbons shader pattern
const TAU: f32 = 6.28318530718;

fn fs_main(uv: vec2<f32>) -> vec4<f32> {
    let aspect = u.res.x / max(u.res.y, 1.0);
    let p = vec2((uv.x * 2.0 - 1.0) * aspect, 1.0 - uv.y * 2.0);
    var col = vec3(0.02, 0.01, 0.05);

    for (var i = 0; i < 5; i++) {
        let fi = f32(i);
        let wave = 0.30 * sin(p.x * (1.5 + fi * 0.4) + u.time * (0.6 + fi * 0.15) + fi * 1.7);
        let d = abs(p.y - wave + 0.22 * fi - 0.44);
        let tint = 0.5 + 0.5 * cos(TAU * (fi * 0.15 + vec3(0.0, 0.33, 0.67)) + u.time * 0.3);
        col += tint * (0.012 / (d + 0.004));
    }

    // soft tone curve keeps the cores bright without turning them into white tape
    col = vec3(1.0) - exp(-col);
    return vec4(pow(clamp(col, vec3(0.0), vec3(1.0)), vec3(0.9)), 1.0);
}
