// fixing the aspect ratio first because i don't want my sphere looking like an egg
// last joke was hilarious forgive me devs (*≧▽≦*)
// my keyboard is gonna start laughing now ( or i think in pain for typing so much )
// and yes, forgive me for too many comments in this file (btw no ai was used, for all of these are written by me, soumalya.)
// i took my time for writing these cuz i love u guys <3 no clanker could have loved yall this much tbh lol they have no inner feelings
// i think this is one of the most important files; so i had to explain a lot uWu

fn fs_main(uv: vec2<f32>) -> vec4<f32> {
    // getting the screen proportions, with a tiny safety check to avoid division by zero
    let aspect = u.res.x / max(u.res.y, 1.0);

    // converting screen coordinates into a centered coordinate system
    // also flipping y because screen coordinates go in the opposite direction
    // and stretching x so the sphere stays round on wider screens
    let p = vec2((uv.x * 2.0 - 1.0) * aspect, 1.0 - uv.y * 2.0);

    // putting my imaginary camera a little in front of the scene
    let ro = vec3(0.0, 0.0, 2.8);

    // sending a ray from the camera through this pixel and into the scene
    let rd = normalize(vec3(p, -1.5));

    // keeping track of how far we've travelled along the ray
    var t = 0.0;

    // i'll use this to remember whether the ray actually found the sphere
    var hit = false;

    // the current position of the ray in 3d space
    var pos = vec3(0.0);

    // walking along the ray, with a maximum of 48 steps per pixel
    for (var i = 0; i < 48; i++) {
        // finding where we are right now
        pos = ro + rd * t;

        // giving the sphere a little life with two sine waves
        // they move in opposite directions over time, making the surface gently wobble
        let wobble = 0.08 * sin(pos.x * 6.0 + u.time * 3.0) * sin(pos.y * 6.0 - u.time * 2.0);

        // the sphere's signed distance function
        // length(pos) gives us the distance from the center, and subtracting the radius
        // tells us how far we are from its surface
        // the wobble gets added to the radius so the sphere isn't perfectly smooth anymore
        let d = length(pos) - (1.0 + wobble);

        // close enough! i'll count this as a surface hit
        if d < 0.002 {
            hit = true;
            break;
        }

        // moving forward by the distance we just calculated
        // this is the whole idea behind ray marching: bigger steps when we're far away,
        // smaller steps as we get closer to the surface
        t += d;

        // no need to keep going forever if the sphere is nowhere to be found
        if t > 8.0 {
            break;
        }
    }

    // nothing was hit, so i'll just use a dark navy background
    if !hit {
        return vec4(0.04, 0.04, 0.07, 1.0);
    }

    // getting an approximate surface normal from the sphere's position
    let n = normalize(pos);

    // moving the light around using sine and cosine
    // this makes the lighting shift as time passes instead of staying frozen
    let light = normalize(vec3(cos(u.time), 1.2, sin(u.time) + 1.0));

    // checking how directly the surface faces the light
    // that little 0.12 keeps the darker areas from becoming completely black
    let diff = max(dot(n, light), 0.12);

    // going with a warm coral-orange for the sphere
    // adding a bit of blue ambient light to give the darker areas some colour too
    let col = vec3(0.95, 0.42, 0.28) * diff + vec3(0.08, 0.12, 0.2);

    // and that's our final pixel, fully opaque
    return vec4(col, 1.0);
}
