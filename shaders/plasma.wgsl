// classic demoscene sine plasma, looks way better on terminal half-blocks than it has any right to
// like bro i have to lock in my math skills pls bless me trig gods ( i like 3blue 1 brown btw hes my fav maths content creator hehe)
fn fs_main(uv: vec2<f32>) -> vec4<f32> {
    let p = uv * 6.0;
    let t = u.time * 1.4;

    var v = sin(p.x + t);
    v += sin(p.y + t * 0.8);
    v += sin(p.x + p.y + t * 0.6);
    v += sin(length(p - vec2(3.0, 3.0)) * 2.0 - t * 1.8);

    let r = 0.5 + 0.5 * sin(v * 3.14159);
    let g = 0.5 + 0.5 * sin(v * 3.14159 + 2.094);
    let b = 0.5 + 0.5 * sin(v * 3.14159 + 4.188);

    return vec4(r, g, b, 1.0);
}
