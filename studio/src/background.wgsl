fn dust(p: vec2f, t: f32, px: f32) -> f32 {
    var h = fract(floor(p).xyx * vec3f(0.1031, 0.11369, 0.13787));
    h += vec3f(dot(h, h.yzx + vec3f(17.71)));
    let seed = fract((h.xxy + h.yzz) * h.zyx);
    let d = (fract(p) - (vec2f(0.17) + seed.xy * 0.66)) / max(px, 0.012);
    let blink = 0.62 + 0.38 * sin(seed.x * 51.0 + t * (0.4 + seed.y));
    let power = seed.z * seed.z * seed.z;
    return blink * power * power / (1.0 + 1.7 * dot(d, d));
}

// Four noise corners at once. Integer hashing keeps the same cloud at a
// given time across native and WebGPU even with a large panning offset.
fn sky_noise(p: vec2f) -> f32 {
    let k = bitcast<vec2u>(vec2i(floor(p)));
    let dx = 0x9e3779b9u;
    let dy = 0x3c6ef372u;
    var h = vec4u(k.x * dx + k.y * dy) + vec4u(0u, dx, dy, dx + dy);
    h = (h ^ (h >> vec4u(16u))) * 0x7feb352du;
    h = (h ^ (h >> vec4u(15u))) * 0x846ca68bu;
    let corners = vec4f(h ^ (h >> vec4u(16u))) * 2.3283064e-10;
    let f = fract(p);
    let q = f * f * (vec2f(3.0) - 2.0 * f);
    let pair = mix(corners.xz, corners.yw, q.x);
    return mix(pair.x, pair.y, q.y);
}

fn sky_nebula(p: vec2f, t: f32) -> vec3f {
    let a = sky_noise(p * 1.43 + vec2f(20.0 + t * 0.019, -41.0));
    let b = sky_noise(p * 2.22 + vec2f(-7.0, 8.0 - t * 0.021));
    let warp = vec2f(0.8 * p.x - 0.25 * p.y + 0.47 * b - 0.245,
                     0.7 * p.y + 0.16 * p.x + 0.44 * a - 0.21);
    var pos = warp * 4.18 + vec2f(3.0, -7.0);
    var amplitude = 1.0;
    var textureSum = 0.0;
    for (var i = 0; i < 5; i++) {
        textureSum += amplitude * (sky_noise(pos) - 0.5);
        amplitude *= 0.55;
        pos = 1.69 * pos + 1.21 * vec2f(pos.y, -pos.x);
    }
    // Filaments concentrate along the edge of a warped hollow shell.
    let edge = length(warp * vec2f(0.85, 1.33)) - 0.776 - 0.016 * g.beat.w;
    let contour = 2.22 * edge + 0.56 * textureSum + 0.82 * (b - 0.5);
    let veil = 0.57 / (1.0 + 6.8 * contour * contour);
    let wisp = 0.85 / (1.0 + 162.0 * contour * contour);
    let haze = (0.083 + 0.29 * smoothstep(-0.63, 0.66, textureSum)) * (0.37 + 1.05 * a);
    let hue = 0.5 + 0.48 * sin(dot(p, vec2f(1.97, 1.24)) + a + 0.77 * textureSum + t * 0.07);
    return sqrt(palette(hue)) * (haze * (0.035 + veil + wisp) * (1.0 + 0.096 * g.mood.z));
}

fn sky_aurora(p: vec2f, t: f32) -> vec3f {
    // Depth comes from two curtains with independently drifting folds.
    var light = vec3f(0.0);
    for (var i = 0; i < 2; i++) {
        let far = i == 1;
        let wind = t * select(0.18, -0.11, far);
        let x = p.x + 0.23 * p.y + 0.083 * p.y * p.y;
        let curve = 0.14 * sin(2.74 * x + wind) + 0.069 * cos(5.62 * x - wind);
        let d = p.y + 0.53 + curve + select(0.0, 0.21, far) - 0.028 * g.beat.w;
        let fold = x * 4.9 + sin(6.3 * x + wind) * 0.44 + 0.26 * wind;
        let ray = sky_noise(vec2f(fold * 2.1, wind)) * 0.68 + sky_noise(vec2f(fold * 11.1, wind)) * 0.32;
        let radial = d + 0.094 * sin(fold * 1.67 - wind);
        let veil = exp(-abs(radial) * select(4.25, 20.0, radial > 0.0));
        let fringe = 1.0 / (1.0 + 490.0 * radial * radial);
        let hue = clamp(select(0.04, 0.73, far) - 0.54 * radial + 0.11 * sin(x + wind), 0.0, 1.0);
        light += sqrt(palette(hue)) * ((0.20 * veil + 0.092 * fringe) * (0.14 + 1.52 * ray) * select(1.0, 0.57, far));
    }
    return light;
}

// This pass is added in display space after the foreground highlight rolloff.
fn backdrop(xy: vec2f, px: f32) -> vec3f {
    let mode = g.lens.z;
    if mode < 0.5 || g.lens.y <= 0.0 { return vec3f(0.0); }
    let t = g.screen.w;
    let camera = 0.076 * sin(g.eye.xy) + vec2f(0.048 * sin(t * 0.06), 0.062 * cos(t * 0.035));
    let p = xy + camera;
    let around = smoothstep(0.33, 0.89, length(xy));
    var sky = vec3f(0.014, 0.019, 0.045);
    if mode < 1.5 {
        sky += around * sky_nebula(p, t);
    } else if mode > 2.5 && mode < 3.5 {
        sky += sky_aurora(p, t) * (0.28 + 0.72 * around);
    } else if mode > 3.5 {
        let a = p + vec2f(0.55 * cos(t * 0.11), 0.37 * sin(t * 0.14));
        let b = 2.0 * p - a;
        sky += sqrt(palette(0.07)) * (0.14 * exp(-2.65 * dot(a, a)));
        sky += sqrt(palette(0.93)) * (0.17 * exp(-2.23 * dot(b, b)));
        return sky * (g.lens.y * (1.0 + 0.13 * g.beat.w));
    }
    let near = xy * (1.0 - 0.005 * g.audio.x) + 1.83 * camera;
    let distant = xy + 0.45 * camera;
    let stars = dust(near * 19.0, t, px * 22.0) + 0.58 * dust(distant * 39.0, t, px * 32.0);
    let grains = dust(distant * 74.0, t, px * 46.0);
    let vivid = mode > 1.5 && mode < 2.5;
    let strength = select(0.88, 2.05, vivid) * (0.38 + 0.62 * around) * (1.0 + 0.19 * g.mood.w);
    sky += vec3f(0.73, 0.84, 1.0) * strength * (stars + 0.31 * grains);
    return sky * g.lens.y;
}
