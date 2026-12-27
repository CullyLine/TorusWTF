// Follow the *far* intersections with two concentric shells. Both fields
// stay behind the choir, with faster parallax on the glass beads nearby.
fn ember_shell(ray: vec3f, pixel: f32, near: bool, amount: f32) -> vec3f {
    let eye = g.observer.xyz;
    let radius = select(12.0, 5.8, near);
    let along = dot(eye, ray);
    let depth = sqrt(max(0.0, along * along + radius * radius - dot(eye, eye))) - along;
    let p = (eye + ray * depth) / radius;
    let latitude = length(p.xz);
    if latitude < 0.28 { return vec3f(0.0); }

    // Integer column count wraps the longitude seam. Each current rises
    // at its own pace, using integrated velocities so a hit never teleports it.
    let columns = select(83.0, 30.0, near);
    let scale = columns * 0.15915494;
    let t = g.screen.z;
    let turn = atan2(p.z, p.x) * 0.15915494 + t * select(-0.0013, 0.0022, near);
    let u = fract(turn) * columns;
    let current = fract((floor(u) + 1.0) * 0.618034);
    let lift = 0.27 * t + 0.052 * g.travel.x + 0.19 * g.travel.z + 1.65 * g.accents.w;
    let v = atan2(p.y, latitude) * scale - lift * (0.55 + current);
    let cell = vec2f(u, v);
    let k = bitcast<vec2u>(vec2i(floor(cell)));
    var h = vec4u(k.x * 0x9e3779b9u + k.y * 0x3c6ef372u) + vec4u(17u, 31u, 67u, 97u);
    h = (h ^ (h >> vec4u(16u))) * 0x7feb352du;
    h = (h ^ (h >> vec4u(15u))) * 0x846ca68bu;
    let seed = vec4f(h ^ (h >> vec4u(16u))) * 2.3283064e-10;
    let density = min(1.0, 0.55 * amount);
    let visibility = smoothstep(0.0, 0.21, density - seed.w) * smoothstep(0.28, 0.68, latitude);
    if visibility <= 0.0 { return vec3f(0.0); }

    let sway = sin(seed.z * 53.0 + t * (0.38 + current) + g.travel.y * 0.16);
    let center = vec2f(0.24 + 0.52 * seed.x + 0.081 * sway, 0.13 + 0.74 * seed.y);
    let delta = (fract(cell) - center) * vec2f(latitude, 1.0);
    let size = select(0.012, 0.018, near) + seed.z * seed.z * select(0.018, 0.043, near);
    let aa = max(0.0001, pixel * scale * depth / radius);
    let r = max(size, 0.56 * aa);
    let local = delta / r;
    let d2 = dot(local, local);
    let hot = 1.0 / (1.0 + d2);
    let color = sqrt(palette(fract(seed.x + seed.y)));
    var light = (color + 0.29) * hot * hot;
    if near {
        // Tiny droplets have a curved colored rim and an offset catchlight.
        let rim = (sqrt(d2) - 0.85) / (0.155 + 0.38 * aa / r);
        let spec = local - vec2f(-0.32, 0.41);
        let glint = 1.0 / (1.0 + 9.0 * dot(spec, spec));
        light = color * (0.5 / (1.0 + rim * rim) + 0.19 * hot) + (0.68 + color) * glint * glint;
    }
    let shimmer = 0.49 + 0.28 * sway + 0.22 * g.audio.z + g.beat.y * (0.42 + 0.41 * sway);
    let fade = 1.0 - smoothstep(0.073, 0.15, length(delta));
    return light * (visibility * shimmer * fade * min(1.0, 1.22 * size / r));
}

fn embers(ray: vec3f, px: f32) -> vec3f {
    let amount = g.detail.x + 2.0 * g.accents.z;
    if amount <= 0.001 { return vec3f(0.0); }
    let pixel = px * dot(ray, g.forward.xyz) / max(0.01, g.observer.w);
    let beads = ember_shell(ray, pixel, true, amount);
    let sparks = ember_shell(ray, pixel, false, amount);
    return (beads + 0.77 * sparks) * sqrt(amount);
}
