struct Globals {
    screen: vec4f,
    audio: vec4f,
    tuning: vec4f,
    low: vec4f,
    mid: vec4f,
    high: vec4f,
};
@group(0) @binding(0) var<uniform> g: Globals;

struct Vertex {
    @builtin(position) position: vec4f,
    @location(0) xy: vec2f,
};

@vertex
fn vs_main(@builtin(vertex_index) id: u32) -> Vertex {
    let corner = vec2f(f32((id << 1u) & 2u), f32(id & 2u));
    let ndc = corner * 2.0 - vec2f(1.0);
    return Vertex(vec4f(ndc, 0.0, 1.0), ndc * vec2f(1.0, -1.0));
}

fn palette(u: f32) -> vec3f {
    let c = mix(mix(g.low.rgb, g.mid.rgb, min(2.0 * u, 1.0)), g.high.rgb, max(0.0, 2.0 * u - 1.0));
    return c * c * c;
}

fn dust(p: vec2f, t: f32, px: f32) -> f32 {
    var h = fract(floor(p).xyx * vec3f(0.1031, 0.11369, 0.13787));
    h += vec3f(dot(h, h.yzx + vec3f(17.71)));
    let seed = fract((h.xxy + h.yzz) * h.zyx);
    let d = (fract(p) - (vec2f(0.17) + seed.xy * 0.66)) / max(px, 0.012);
    let blink = 0.62 + 0.38 * sin(seed.x * 51.0 + t * (0.4 + seed.y));
    let power = seed.z * seed.z * seed.z;
    return blink * power * power / (1.0 + 1.7 * dot(d, d));
}

// Parameterize the torus by projected azimuth. Each ribbon carries sixteen
// filaments wound around the tube. Process four at once and use the analytic
// slope of the projected curve to keep line weights consistent through bends.
fn field(p: vec2f, px: f32, t: f32) -> vec3f {
    let r = length(p);
    if r < 0.03 || r > 1.24 { return vec3f(0.0); }
    let a = atan2(p.y, p.x);
    let bass = g.audio.x;
    let body = g.audio.y;
    let air = g.audio.z;
    let kick = g.audio.w;
    let twist = g.tuning.y * 2.0;
    let glow = g.tuning.z;
    let bloom = g.tuning.w > 0.5 && g.tuning.w < 1.5;
    let vortex = g.tuning.w > 1.5;
    let ripple = 2.0 * a + 0.28 * t;
    let curl = 5.0 * a - 0.53 * t;
    let phase = twist * (0.75 * sin(ripple) + 0.28 * sin(curl));
    let slope = twist * (1.50 * cos(ripple) + 1.40 * cos(curl));
    var spine = 0.592 + 0.035 * sin(3.0 * a + 0.5 * t) + 0.025 * cos(2.0 * a - 0.32 * t);
    var ds = 0.105 * cos(3.0 * a + 0.5 * t) - 0.05 * sin(2.0 * a - 0.32 * t);
    if bloom {
        spine = 0.493 + 0.143 * cos(6.0 * a + t * 0.28);
        ds = -0.858 * sin(6.0 * a + t * 0.28);
    }
    if vortex {
        spine = 0.511 + 0.082 * cos(2.0 * a + t * 0.22);
        ds = -0.164 * sin(2.0 * a + t * 0.22);
    }
    spine += 0.051 * bass + 0.044 * kick;
    let hue = 2.0 * a + 0.8 * sin(3.0 * a - 0.2 * t) + 1.0 + t * 0.18;
    let fog = exp(-15.0 * (r - spine) * (r - spine));
    var light = palette(0.5 + 0.5 * sin(hue)) * (0.021 * glow * fog);
    for (var i = 0; i < 5; i++) {
        let n = f32(i);
        let main = i < 3;
        let direction = select(-1.0, 1.0, main);
        var beta = select(-2.0 * a + 0.5 * phase - t * 0.25 + (n - 3.0) * 3.14159 + 0.6,
                           3.0 * a + phase + t * 0.32 + n * 2.094395, main);
        var db = select(-2.0 + 0.5 * slope, 3.0 + slope, main);
        var width = 0.212 + 0.028 * sin(4.0 * a - t * 0.3 + n * 1.1);
        var dw = 0.112 * cos(4.0 * a - t * 0.3 + n * 1.1);
        if bloom {
            beta = direction * 6.0 * a + n * 1.256637 + t * 0.32 + phase * 0.4;
            db = direction * 6.0 + 0.4 * slope;
            width = 0.17 + 0.033 * sin(3.0 * a + t * 0.28 + n);
            dw = 0.099 * cos(3.0 * a + t * 0.28 + n);
        }
        if vortex {
            beta = direction * a + n * 1.256637 + t * 0.5 + 0.21 * phase;
            db = direction + 0.21 * slope;
            width = 0.21 + 0.024 * sin(3.0 * a + t * 0.44 + n);
            dw = 0.072 * cos(3.0 * a + t * 0.44 + n);
        }
        width += 0.034 * bass;
        beta += 0.44 * body * direction;
        let bend = a * 3.0 + t * 0.46 + n * 1.23;
        let spread = select(select(0.41, 0.82, main), 0.58, vortex) * (0.78 + 0.22 * twist);
        let tint = palette(0.5 + 0.5 * sin(hue + n * 0.62));
        let wave = 0.5 + 0.5 * sin(3.0 * a + t * 0.55 + n * 2.47);
        let pulse = (0.12 + 0.85 * wave * wave * wave + 0.21 * body) * select(0.65, 1.0, main);
        var threads = vec4f(0.0);
        var glints = vec4f(0.0);
        for (var j = 0; j < 16; j += 4) {
            let index = vec4f(f32(j)) + vec4f(0.0, 1.0, 2.0, 3.0);
            let seed = (index + vec4f(n * 16.0 + 1.0)) * 0.618033;
            let rnd = fract(fract(seed * 0.65) * 93.18);
            let q = (index - vec4f(7.5) + 0.8 * (rnd - vec4f(0.5))) / 7.5;
            let b = vec4f(beta) + q * spread + q * q * (0.13 * sin(bend));
            let turn = vec4f(db) + q * q * (0.39 * cos(bend));
            let w = vec4f(width) + q * 0.034;
            let cs = cos(b);
            let sn = sin(b);
            let radius = vec4f(spine) + w * cs + q * 0.02 + rnd * 0.004;
            let dr = vec4f(ds) + dw * cs - w * sn * turn;
            let depth = sn * 0.5 + vec4f(0.5);
            let inv = vec4f(1.0);
            let offset = vec4f(r) - radius;
            let d2 = offset * offset * radius * radius / (radius * radius + dr * dr + vec4f(0.00001));
            let weight = (vec4f(0.16) + 3.9 * rnd * rnd * rnd * rnd) * (vec4f(0.22) + depth * depth * 1.25);
            let lineWidth = max(vec4f(px * 0.52), vec4f(0.00096) + 0.0011 * rnd * rnd);
            let line = inv / (inv + d2 / (lineWidth * lineWidth));
            let halo = 0.11 / (inv + d2 * 11500.0) + 0.0087 / (inv + d2 * 410.0);
            threads += weight * (line * line + glow * halo) / (inv + offset * offset * 5.0);

            // Moving point lights on the same filaments. Estimate each point's
            // radial displacement from its angular distance and local slope.
            let da = (fract(vec4f(a * 1.75070437 + t * 0.1 * direction) + seed * 1.8) - vec4f(0.5)) * 0.57119866;
            let radial = offset + dr * da;
            let star = inv / (inv + (radial * radial + da * da * r * r) / (0.000006 + px * px * 0.12));
            let size = fract(rnd * 17.37);
            glints += (1.22 * star + 6.0 * star * star) * size * size * size;
        }
        light += (tint + vec3f(0.012)) * (pulse * dot(threads, vec4f(1.0)));
        light += (vec3f(0.44) + 0.56 * tint) * ((0.76 + 2.5 * air) * dot(glints, vec4f(1.0)));
    }
    let fade = smoothstep(0.03, 0.24, r) * (1.0 - smoothstep(1.0, 1.24, r));
    return light * (fade * fade * (1.0 + 0.6 * kick));
}

@fragment
fn fs_main(v: Vertex) -> @location(0) vec4f {
    let size = max(1.0, min(g.screen.x, g.screen.y));
    let xy = v.xy * g.screen.xy / size;
    let px = 2.0 / size;
    let t = g.screen.z;
    let roll = -0.30 - 0.14 * sin(t * 0.25);
    let axis = vec2f(cos(roll), sin(roll));
    var tilt = 0.81 + 0.08 * sin(t * 0.3);
    if g.tuning.w > 0.5 { tilt = select(0.98, 0.69, g.tuning.w > 1.5); }
    let p = vec2f(dot(xy, axis), dot(xy, vec2f(-axis.y, axis.x)) / tilt);
    let zoom = max(0.01, g.tuning.x);
    let light = field(p / zoom, px / zoom, t);
    let tone = sqrt(vec3f(1.0) - exp(-light));
    let stars = dust(xy * 23.0, g.screen.w, px * 23.0) + 0.42 * dust(xy * 63.0, g.screen.w, px * 63.0);
    let base = vec3f(0.015, 0.023, 0.047) + vec3f(0.47, 0.63, 0.84) * stars;
    return vec4f(base + tone * 0.972, 1.0);
}
