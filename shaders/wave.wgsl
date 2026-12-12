// glowing neon ribbons, nice and clean when you want to float ratatui widgets on top
// bless me again (；一_一)
fn fs_main(uv: vec2<f32>) -> vec4<f32> {
    let p = uv * 2.0 - 1.0;
    var col = vec3(0.03, 0.03, 0.06);

    for (var i = 0; i < 4; i++) {
        let fi = f32(i);
        let wave = sin(p.x * (2.5 + fi * 0.7) + u.time * (1.2 + fi * 0.3) + fi) * 0.35;
        let dist = abs(p.y - wave);
        let glow = 0.015 / max(dist, 0.004);
        let tint = vec3(0.2 + 0.2 * fi, 0.55, 0.95 - 0.15 * fi);
        col += tint * glow;
    }

    return vec4(clamp(col, vec3(0.0), vec3(1.0)), 1.0);
}
