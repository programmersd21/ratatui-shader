// crisp bounded ribbons without additive white blowout, compresses cleanly in gifs
fn fs_main(uv: vec2<f32>) -> vec4<f32> {
    let p = uv * 2.0 - 1.0;
    var col = vec3(0.05, 0.05, 0.08);

    let colors = array<vec3<f32>, 4>(
        vec3(0.96, 0.36, 0.42),
        vec3(0.98, 0.72, 0.25),
        vec3(0.24, 0.84, 0.68),
        vec3(0.32, 0.62, 0.98),
    );

    for (var i = 0; i < 4; i++) {
        let fi = f32(i);
        let offset = (fi - 1.5) * 0.24;
        let wave = offset + sin(p.x * (2.2 + fi * 0.4) + u.time * (1.4 + fi * 0.25) + fi) * 0.22;
        let dist = abs(p.y - wave);

        // tight core + controlled falloff so colors stay separated instead of bleeding
        let core = smoothstep(0.032, 0.006, dist);
        let halo = smoothstep(0.11, 0.01, dist) * 0.25;
        col = mix(col, colors[i], clamp(core + halo, 0.0, 1.0));
    }

    return vec4(col, 1.0);
}
