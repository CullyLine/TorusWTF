// Distances are in units of half the short side, before the host camera.
const GEO_TAU: f32 = 6.283185307;
const GEO_EIGHTH: f32 = 0.7853981634;

fn geo_bell(d: f32) -> f32 {
    return 1.0 / (1.0 + d * d);
}

fn geo_line(d: f32, width: f32, px: f32) -> f32 {
    let w = max(width, px * 0.62);
    let core = geo_bell(d / w);
    return min(1.0, 1.35 * width / w) * (core * core + 0.16 * g.tuning.z * geo_bell(d / (4.0 * w)));
}

fn geo_rot(q: vec2f, angle: f32) -> vec2f {
    let axis = vec2f(cos(angle), sin(angle));
    return vec2f(dot(axis, q), dot(vec2f(-axis.y, axis.x), q));
}

fn geo_cell(key: vec2f) -> vec3f {
    var s = fract(key.xyx * vec3f(0.1031, 0.11369, 0.13787));
    s += vec3f(dot(s, s.yzx + vec3f(31.79)));
    return fract((s.xxy + s.yzz) * s.zyx);
}

// Each sector is a radial slice of one bevelled petal. Four supporting
// planes meet at its raised ridge, mirrored about the long axis.
fn geo_crown(q: vec2f, px: f32, t: f32, layer: i32, under: vec3f) -> vec3f {
    let i = f32(layer);
    let dir = select(1.0, -1.0, layer == 1);
    let signal = g.audio[2 - layer];
    let hinge = array<f32, 3>(0.125, 0.212, 0.390);
    let span = array<f32, 3>(0.286, 0.380, 0.342);
    let breadth = array<f32, 3>(0.069, 0.106, 0.091);
    let hoop = array<f32, 3>(0.111, 0.445, 0.785);
    let phase = t * (0.082 - 0.015 * i) + 0.155 * g.travel.w + 0.085 * g.travel.z;
    let turn = dir * (phase + 0.115 * g.travel.y + 0.175 * g.beat.x + 0.085 * signal + 0.085 * (2.0-i) * g.travel.x)
        + select(0.0, GEO_EIGHTH * 0.5, layer == 1) + (i - 1.0) * (g.tuning.y - 0.5) * 0.62;
    let radius = length(q);
    let a = atan2(q.y, q.x);
    let sector = (fract((a - turn) / GEO_EIGHTH + 0.5) - 0.5) * GEO_EIGHTH;
    let beat = g.audio.w;
    let full = min(1.0, g.mood.y);
    let start = hinge[layer] + (0.014 + 0.034 * i) * beat + 0.041 * signal
        + 0.040 * full - 0.051 * g.mood.x + 0.008 * sin(phase * 5.0 + i);
    let fold = 0.35 + 0.20 * sin(t * 0.61 + 1.7 * i) + 0.31 * g.beat.x - 0.44 * beat + 0.16 * g.audio.y;
    let blade = span[layer] * (0.766 + 0.236 * cos(fold * 1.84) + 0.084 * signal);
    let w = breadth[layer] * (1.0 + 0.18 * g.mood.z + 0.12 * signal);
    let x = (radius * cos(sector) - start) / blade;
    let y = radius * sin(sector) / w;
    let ay = abs(y);
    let color = palette(1.0 - i * 0.5);
    let accent = palette(0.5 + 0.48 * sin(2.8 * i + 0.6 * t));
    let frost = mix(color, vec3f(1.0), 0.39);

    // Broken metal hoops, indexed gems, and a dotted counter-rotating track.
    let hoopR = hoop[layer] + 0.032 * signal + (0.014 + 0.034 * i) * beat + 0.032 * full;
    let ringD = radius - hoopR;
    let arc = abs(fract((a + turn * 0.73) / GEO_EIGHTH + 0.5) - 0.5);
    let arcMask = smoothstep(0.085, 0.106, arc);
    let tick = (fract((a + turn * 0.73) * (48.0 + 32.0 * i) / GEO_TAU + 0.5) - 0.5) * 0.027;
    let gem = length(vec2f(ringD, arc * GEO_EIGHTH * radius));
    let gemD = 0.009 + 0.004 * i + 0.006 * g.beat.y;
    let track = arcMask * (0.19 * geo_line(ringD, 0.004, px) + 0.31 * geo_line(ringD + 0.009, 0.0014, px));
    let markers = geo_line(length(vec2f(ringD - 0.013, tick)), 0.002, px) * arcMask;
    var ink = under + color * (track + 0.015 * g.tuning.z * geo_bell(ringD / 0.039));
    ink += frost * ((0.21 + 0.38 * g.beat.y) * markers + 0.43 * geo_line(gem - gemD, 0.002, px)
        + (0.64 + 0.26 * g.audio.z) * geo_line(gem, gemD * 0.46, px));
    // The outer crown carries eight mirrored fans of spectrum-driven needles.
    // Each tip travels on its own band, independent of global bass expansion.
    if layer == 2 && ringD > 0.008 && ringD < 0.188 {
        let fan = arc * 36.0;
        let band = min(1.4, spectrum((floor(fan)+0.5)/18.0));
        let len = 0.026 + band * (0.039+0.037*g.beat.z) + 0.016*sin(6.28*arc);
        let tangent = (fract(fan)-0.5)*0.018;
        let needle = geo_line(tangent,0.001,px)*smoothstep(0.014,0.027,ringD)*(1.0-smoothstep(len-0.004,len+0.004,ringD));
        let tip = geo_line(length(vec2f(tangent,ringD-len)),0.0017+0.0016*g.beat.y,px);
        ink += mix(color,accent,arc*2.0)*(0.14+0.38*band)*needle + frost*(0.12+0.54*band)*tip;
    }
    if x < -0.12 || x > 1.12 || ay > 1.42 { return ink; }

    let profile = min(min(2.44 * x, 0.175 + 1.47368 * x),
                      min(1.0 - 1.21739 * (x - 0.56), 3.42857 * (1.0 - x)));
    let d = (profile - ay) * w;
    let cover = smoothstep(-px, px, d);
    let ridge = min(min(2.44 * x - ay, (0.175 + 1.47368 * x - ay) * 1.30),
                    min((1.0 - 1.21739 * (x - 0.56) - ay) * 1.20, 3.42857 * (1.0 - x) - ay));
    let normalAngle = a - sector;
    let lamp = geo_rot(vec2f(-0.49, -0.68), normalAngle + 0.25 * sin(phase));
    let facet = select(select(0.62, 0.27, x < 0.39), select(-0.38, -0.79, x > 0.74), x > 0.55);
    let normal = normalize(vec3f(-facet + sin(fold), sign(y) * 0.79, 0.84));
    let key = clamp(dot(normal, vec3f(lamp, 0.55)), 0.0, 1.0);
    let sheen = geo_bell((key - 0.89 + 0.12 * ridge) / 0.098);
    let glass = mix(color, accent, clamp(0.64 * ridge + 0.16 * key, 0.0, 1.0));
    var face = glass * (0.055 + 0.22 * key + 0.109 * sheen + 0.060 * signal);
    // Engraved veins, a double rim and the central inset stone.
    let curve = 0.69 * sin(3.14159265 * clamp(x, 0.0, 1.0));
    let vein = geo_line((curve - ay) * w, 0.0016, px) + 0.6 * geo_line((curve * 0.81 - ay) * w, 0.0011, px);
    let point = vec2f((x - 0.57) * 2.75, y);
    let jewel = (abs(point.x) + abs(point.y)) * w;
    let stone = w * (0.34 + 0.10 * signal + 0.065 * sin(t + i));
    let facetLight = 0.51 + 0.13 * sign(y) + 0.12 * sign(point.x);
    face += frost * (0.22 * vein + 0.18 * geo_line(ay * w, 0.0016, px));
    face = mix(face, accent * facetLight, 1.0 - smoothstep(stone - px, stone + px, jewel));
    face += frost * (0.42 * geo_line(jewel - stone, 0.002, px) + 0.29 * geo_line(jewel, 0.006, px));
    ink = mix(ink, face, cover * 0.965);
    ink += frost * (0.36 + 0.16 * g.beat.y) * geo_line(d, 0.0021, px);
    let rimFog = geo_bell(d / 0.021) * (1.0 - smoothstep(0.018, 0.029, abs(d)));
    ink += color * (0.23 * geo_line(d - 0.008, 0.0011, px) + 0.042 * g.tuning.z * rimFog);
    return ink;
}

// Eight satellites thread through the spaces between crowns. The bass moves
// the gems out, snares index their ring and hats light the inset pearls.
fn geo_filigree(q: vec2f, px: f32, t: f32) -> vec3f {
    let r = length(q);
    if r < 0.20 || r > 0.94 { return vec3f(0.0); }
    let kick = min(1.0, g.audio.w);
    let a = atan2(q.y, q.x) - 0.052 * t - 0.155 * g.travel.w - 0.085 * g.travel.z
            - 0.115 * g.travel.y - 0.086 * g.beat.x - 0.62 * (g.tuning.y - 0.5);
    let bend = 8.0 * a + 0.52 * sin(8.0 * r - t + g.travel.y);
    let loopR = 0.506 + 0.047 * kick + 0.024 * g.audio.x + 0.117 * cos(bend);
    let cord = abs(r - loopR) - 0.084;
    let lateral = (abs(fract(a / GEO_EIGHTH + 0.5) - 0.5) - 0.5) * 0.45;
    let radial = abs(r - 0.60 - 0.020 * g.audio.x - 0.048 * kick - 0.062 * g.mood.y);
    let frameD = abs(lateral) + 0.67 * radial - 0.052;
    let pearl = length(vec2f(lateral, radial));
    let enamel = palette(0.65 + 0.31 * sin(0.64 * t + 8.0 * a));
    let wire = 0.16 * geo_line(cord, 0.002, px) + 0.082 * geo_line(cord + 0.014, 0.0018, px);
    let stone = 0.22 * geo_line(frameD, 0.002, px) + 0.14 * geo_line(pearl - 0.022, 0.0015, px)
                + (0.34 + 0.40 * g.beat.y) * geo_line(pearl, 0.006 + 0.003 * g.audio.z, px);
    return enamel * wire + mix(enamel, vec3f(1.0), 0.36) * stone;
}

fn mandala(p: vec2f, px: f32, t: f32) -> vec3f {
    if length(p) > 1.08 { return vec3f(0.0); }
    let parallax = vec2f(0.17 * sin(t * 0.31) + 0.16 * sin(g.eye.x),
                         0.22 * cos(t * 0.27) + 0.14 * sin(g.eye.y));
    let q = p + parallax * dot(p, parallax) * 0.55;
    var light = geo_filigree(q, px, t);
    for (var layer = 2; layer >= 0; layer--) {
        let crown = q - parallax * ((1.0 - f32(layer)) * 0.078 + 0.043 * g.beat.z);
        if dot(crown, crown) > 0.0001 {
            light = geo_crown(crown, px, t, layer, light);
        }
    }
    return 1.23 * light * (1.0 - smoothstep(0.99, 1.08, length(p)));
}

// Bursts sweep once. With Reveal or Continuous selected the same path loops.
fn geo_cycle(layer: vec4f, rate: f32) -> f32 {
    return select(fract(layer.w * rate), layer.z, layer.z > 0.0);
}

fn geo_particles() -> f32 {
    return clamp(g.detail.x + 2.0 * g.accents.z, 0.0, 3.0);
}

// The metal and ribbons share an inclined spine. Each uses its own tube
// radius and local clock so that either surface works without the other.
fn geo_metal(a: f32, outward: vec2f, pitch: f32, d: f32, px: f32, layer: vec4f) -> vec3f {
    let phase = layer.w * 0.83;
    let tube = 0.143 + 0.010 * sin(phase + 2.0 * a) + 0.049 * layer.y;
    let radial = d + 0.013 * layer.y * sin(4.0 * a - phase);
    let u = clamp(radial / tube, -1.0, 1.0);
    let v = sqrt(max(0.0, 1.0 - u*u));
    let phi = asin(u) + sin(pitch) * sin(a);
    let tangentZ = cos(a) * sin(pitch);
    let normal = normalize(vec3f(outward * u + vec2f(outward.y, -outward.x) * v * tangentZ,
                                  v * sqrt(max(0.0, 1.0 - tangentZ * tangentZ))));
    let diff = 0.50 + 0.50 * dot(normal, normalize(vec3f(-0.7, -0.63, 0.81)));
    let reflected = reflect(vec3f(0.0, 0.0, -1.0), normal);
    let glint = geo_bell((reflected.y + 0.41 * reflected.x + 0.31) / 0.077);
    let ripple = 3.0 * phi + 2.0 * a - phase + (0.64 + g.tuning.y) * sin(4.0 * a + phase);
    let tint = palette(0.5 + 0.36 * sin(a - 0.31 * phase + u) + 0.13 * sin(ripple));
    let silver = mix(tint, vec3f(1.0), 0.28);
    var surface = tint * (0.044 + 0.23 * diff * diff + 0.14 * (1.0 - v));
    surface += silver * (glint * (0.15 + 0.12 * layer.y) + 0.075 * geo_bell(7.0 * sin(ripple)));
    let gap = abs(radial) - tube;
    let body = surface * (1.0 - smoothstep(-px, px, gap));
    return layer.x * (body + silver * 0.38 * geo_line(gap, 0.0027, px)
         + tint * g.tuning.z * 0.064 * geo_bell(gap / 0.042));
}

fn geo_bands(a: f32, pitch: f32, d: f32, px: f32, layer: vec4f) -> vec3f {
    let tube = 0.17 + 0.019 * layer.y;
    let u = clamp(d / tube, -1.0, 1.0);
    let phi = asin(u) + sin(pitch) * sin(a);
    let wr = max(px / (tube * sqrt(max(0.0256, 1.0 - u*u))), 0.005);
    let phase = layer.w * 0.53;
    let bend = (0.21 + 0.84 * g.tuning.y) * sin(2.0*a - phase) + 0.46 * layer.y * sin(3.0*a + phase);
    var surface = vec3f(0.0);
    for (var hand = 0; hand < 2; hand++) {
        let s = select(-1.0, 1.0, hand == 0);
        let braid = phi + s * (2.0 * a + phase) + bend;
        let lane = fract(braid * (7.0 / GEO_TAU) + 0.5) - 0.5;
        let border = abs(lane) - 0.115;
        let metal = palette(0.5 + 0.48 * sin(a + s * 1.7 + 0.4 * phase));
        let edge = mix(metal, vec3f(1.0), 0.32);
        let light = 0.41 + 0.24 * sin(a * 4.0 + s * 2.0 * phi + phase) + 0.12 * layer.y;
        let cover = 1.0 - smoothstep(-wr, wr, border);
        surface *= 1.0 - 0.65 * geo_bell((border - 0.025) * 12.0);
        surface = mix(surface, metal * (0.065 + 0.26 * light + 0.056 * sin(28.0 * lane)), cover);
        surface += edge * (light * geo_line(border, 0.017, wr) + 0.095 * geo_line(lane, 0.017, wr));
    }
    return layer.x * surface * (1.0 - smoothstep(-px, px, abs(d) - tube));
}

fn torus_field(p: vec2f, px: f32, t: f32) -> vec3f {
    if dot(p,p) > 1.38 { return vec3f(0.0); }
    let q = geo_rot(p, 0.28 + 0.21 * sin(0.16 * t) + 0.12 * sin(g.eye.x));
    let pitch = 0.63 + 0.156 * sin(t * 0.23) + 0.09 * sin(g.eye.y);
    let tilt = cos(pitch);
    let major = 0.604 + 0.018 * sin(t * 0.27);
    let axes = vec2f(major, major * tilt);
    let plane = q / vec2f(1.0, tilt);
    let r = length(plane);
    if r < 0.012 || r > 1.30 { return vec3f(0.0); }
    let theta = atan2(plane.y, plane.x);
    var light = vec3f(0.0);
    if (g.layers[0].x + g.layers[1].x > 0.0) && r > 0.19 && r < 1.045 {
        // Newton projection onto the central ellipse.
        var a = theta;
        for (var k = 0; k < 2; k++) {
            let direction = vec2f(cos(a), sin(a));
            let center = axes * direction;
            let tangent = axes * vec2f(-direction.y, direction.x);
            let error = q - center;
            a += clamp(dot(tangent, error) / max(0.07, dot(tangent,tangent) + dot(error,center)), -0.26, 0.26);
        }
        let dir = vec2f(cos(a), sin(a));
        let outward = normalize(dir / axes);
        let d = dot(q - axes * dir, outward) - 0.013 * sin(3.0*a + 0.53*t);
        if g.layers[0].x > 0.0 {
            light += geo_metal(a, outward, pitch, d, px, g.layers[0]);
        }
        if g.layers[1].x > 0.0 {
            light += geo_bands(a, pitch, d, px, g.layers[1]);
        }
    }
    let pearls = g.layers[2];
    if pearls.x > 0.0 && r > 0.6 {
        let a = theta - 0.35 * pearls.w - 0.36 * pearls.z - 0.3 * g.accents.w;
        let cell = a * 27.0 / GEO_TAU;
        let along = (fract(cell+0.5)-0.5) * 0.2;
        let path = r - 0.916 - 0.074 * sin(4.0*a + pearls.w) - 0.046 * pearls.y;
        let d = length(vec2f(along, path));
        let size = 0.010 + 0.009 * pearls.y + 0.004 * cos(9.0*a);
        let color = palette(0.5 + 0.46 * sin(3.0*a));
        let core = geo_line(d, size * 0.6, px);
        light += pearls.x * geo_particles() * (color * (0.39 * geo_line(d-size, 0.003, px)
             + 0.12 * geo_line(path, 0.0019, px)) + mix(color, vec3f(1.0), 0.46) * core);
    }
    let hoops = g.layers[3];
    if hoops.x > 0.0 {
        let age = geo_cycle(hoops, 0.58);
        let d = r - 0.24 - 1.01 * age;
        let color = palette(0.08 + 0.84 * age);
        let mask = smoothstep(0.0, 0.11, age) * (1.0 - smoothstep(0.8, 1.0, age));
        light += mask * hoops.x * (mix(color, vec3f(1.0), 0.23) * geo_line(d, 0.005 + 0.004 * hoops.y, px)
            + color * (0.38 * geo_line(d+0.046, 0.0023, px) + 0.12 * geo_bell(d/0.039)));
    }
    let spokes = g.layers[4];
    if spokes.x > 0.0 && r < 0.61 {
        let spin = theta + 0.22 * spokes.w + 0.32 * spokes.z;
        let sector = (fract(spin * 16.0/GEO_TAU + 0.5)-0.5) * GEO_TAU / 16.0;
        let spoke = spin - sector;
        let reach = 0.14 + 0.078 * spokes.y + 0.048 * cos(8.0 * spoke);
        let y = r * sector;
        let d = abs(y) + 0.030 * (abs(r - 0.315) / reach - 1.0);
        let facet = 0.17 + 0.07 * sign(y) + 0.045 * sign(r - 0.315);
        let crystal = palette(0.5 + 0.43 * sin(5.0 * spoke));
        light += spokes.x * crystal * (facet * (1.0 - smoothstep(-px,px,d)) + 0.49 * geo_line(d,0.0024,px));
    }
    let knot = g.layers[5];
    if knot.x > 0.0 && r < 0.44 {
        // Two turns of a trefoil, interleaved at three crossings.
        let a = theta - knot.w * 0.30;
        let halfTurn = 1.5*a;
        let winding = (0.075 + knot.y * 0.02) * cos(halfTurn);
        let u = r - 0.193 - 0.018 * sin(3.0*a + knot.w);
        let color = palette(0.5 + 0.4 * sin(3.0 * a - knot.w));
        let front = geo_line(abs(u - winding)-0.014,0.004,px) * (0.58 + 0.31 * sin(halfTurn));
        let back = geo_line(abs(u + winding)-0.014,0.004,px) * (0.58 - 0.31 * sin(halfTurn));
        light += knot.x * (mix(color,vec3f(1.0),0.19) * (front + back)
            + color * 0.25 * geo_bell((abs(u) - abs(winding)) / 0.014));
    }
    let magnet = g.layers[6];
    if magnet.x > 0.0 {
        // Field lines fold from the hole around to the outside of the band.
        let arc = 4.0 * theta + 0.64 * magnet.w + 0.52 * sin(6.0 * r - magnet.w);
        let d = r - major - (0.37 + 0.081 * magnet.y) * sin(arc);
        let z = 0.5 + 0.5 * cos(arc);
        let wires = geo_line(abs(d)-0.041, 0.0038,px) + 0.48 * geo_line(d,0.008,px);
        light += magnet.x * palette(0.09 + 0.82*z) * (0.12 + 0.64*z) *
            (wires + 0.15 * geo_bell(d/0.049));
    }
    let shards = g.layers[7];
    if shards.x > 0.0 && r > 0.36 {
        let age = geo_cycle(shards, 0.33);
        let cell = (theta - 0.19 * shards.w - 0.33 * age) * 43.0 / GEO_TAU;
        let id = floor(cell);
        let rnd = geo_cell(vec2f(id - floor(id / 43.0) * 43.0, 7.0));
        let x = (fract(cell)-0.5)*0.13;
        let y = r - 0.56 - age * (0.34 + rnd.z * 0.55) - 0.12*rnd.y;
        let blade = geo_rot(vec2f(x,y), (rnd.x - 0.5) * 0.54);
        let w = 0.009 + 0.014 * rnd.y + 0.009 * shards.y;
        let d = abs(blade.x) + abs(blade.y) * 0.34 - w;
        let tint = palette(rnd.z);
        let face = 0.26 + 0.11 * sign(blade.x) + 0.09 * sign(blade.y);
        let weight = sin(3.14159 * age) * shards.x * geo_particles();
        light += weight * (tint * (face * (1.0 - smoothstep(-px,px,d)) + 0.075*geo_bell(d/0.021))
            + mix(tint,vec3f(1.0),0.32) * 0.52 * geo_line(d,0.0028,px));
    }
    return light * smoothstep(0.012,0.068,r) * (1.0-smoothstep(1.05,1.17,length(p))) *
        (1.0-smoothstep(1.16,1.30,r));
}

// The central ribbon uses actual signed PCM. The other contours share a
// quiet scaffold, so they never inherit the ribbon's signal assignment.
fn waveform(p: vec2f, px: f32, t: f32) -> vec3f {
    let q = geo_rot(p, -0.056 + 0.054 * sin(t * 0.29));
    let x = q.x / 0.90;
    if abs(x) >= 1.0 || abs(q.y) > 0.89 { return vec3f(0.0); }
    let u = 0.5 + 0.5 * x;
    let window = sqrt(max(0.0, 1.0 - x * x));
    let edge = 1.0 - smoothstep(0.93, 1.0, abs(x));
    let amplitude = clamp(g.detail.y, 0.0, 3.0);
    let wave = window * min(amplitude, 1.42);
    let axis = q.y - wave * (0.081 * sin(4.9 * x - t * 0.49) + 0.044 * cos(8.9 * x + t));
    let hue = 0.5 + 0.42 * x + 0.069 * sin(t * 0.63 + x * 6.0);
    let tint = palette(hue);
    let pearl = mix(tint, vec3f(1.0), 0.37);
    var light = vec3f(0.0);
    let ribbon = g.layers[0];
    if ribbon.x > 0.0 {
        let left = sample_wave(u - 0.008);
        let right = sample_wave(u + 0.008);
        let pcm = sample_wave(u) * 0.60 + 0.2 * (left + right);
        let rise = (0.085 + 0.068 * ribbon.y) * window * amplitude;
        let flex = 0.054 * ribbon.y * sin(7.0*x + ribbon.w);
        let front = clamp(pcm * rise + wave * flex, -0.23, 0.23);
        let slope = min(8.0, abs(right - left) * rise * 36.5);
        let projected = max(0.60, inverseSqrt(1.0 + slope * slope));
        let thickness = max(0.005, window * (0.022 + 0.014 * ribbon.y));
        let d = (axis - front) * projected;
        let rim = abs(d) - thickness;
        let cut = smoothstep(-0.66, 0.59, d / thickness);
        let spec = geo_bell((d / thickness + 0.47) * 6.2);
        let body = tint * (0.27 - 0.19 * cut) + pearl * (0.195 * spec);
        light += ribbon.x * (body * (1.0 - smoothstep(-px,px,rim))
             + pearl * (0.32 + 0.12 * ribbon.y) * geo_line(rim, 0.0027, px)
             + tint * (0.32 * geo_line(d, 0.0017, px) + g.tuning.z * 0.11 * geo_bell(rim/0.034)));
    }
    let sheets = g.layers[1];
    if sheets.x > 0.0 && abs(axis) < 0.59 {
        let depth = window * (0.082 + min(0.23, amplitude * (0.095 + 0.098 * sheets.y)));
        let swirl = 5.4*x + sheets.w * 0.82 + 1.27 * g.tuning.y;
        let back = palette(1.0-hue);
        for (var j=1; j<=12; j++) {
            let z = f32(j)/12.0;
            let trace = depth*z*(sin(swirl + z * 2.58) - 0.71);
            let strand = mix(tint, back, z);
            let spark = abs(fract(27.0 * x + z * 8.0 - 1.84 * sheets.w) - 0.5);
            light += sheets.x * strand * (0.11 + 0.09*z + 0.21*geo_bell(spark/0.063))
                  * geo_line(axis - trace, 0.0023, px);
        }
    }
    let sub = g.layers[2];
    if sub.x > 0.0 {
        let phase = 6.0 * x - 0.93 * sub.w;
        let d = axis - window*0.12 - wave * (0.152 + 0.13 * sub.y) * (0.54 + 0.46 * cos(phase));
        let width = window * (0.011 + 0.016 * sub.y);
        let ring = abs(d) - width;
        light += sub.x * palette(0.18 + 0.16*sin(phase)) * (0.34 * geo_line(ring, 0.0031, px)
            + 0.18 * geo_bell(d/(width + px)) + 0.26 * geo_line(d, 0.0027, px));
    }
    let spray = g.layers[3];
    if spray.x > 0.0 {
        let side = sign(axis);
        let age = geo_cycle(spray, 0.79);
        let cell = x * 53.0 - 0.9 * side * sin(18.0 * x + spray.w) * age - g.accents.w;
        let rnd = geo_cell(vec2f(floor(cell),side));
        let along = (fract(cell) - 0.5) * 0.019;
        let lift = window * (0.052 + (0.09 + 0.52 * rnd.z) * age);
        let d = length(vec2f(along, (abs(axis)-lift) * (0.44 + rnd.x * 0.39)));
        let gain = spray.x * geo_particles() * sin(age * 3.14159);
        light += gain * mix(palette(rnd.y),vec3f(1.0),0.34) * (0.62 + rnd.y)
            * geo_line(d,0.0027 + 0.0021 * spray.y,px);
    }
    let fronts = g.layers[4];
    if fronts.x > 0.0 {
        let age = geo_cycle(fronts, 0.62);
        let d = abs(x) - (0.075 + 0.99*age) + axis*axis*1.57;
        let weight = fronts.x * geo_bell(axis/0.184) * smoothstep(0.0,0.09,age);
        light += weight * (pearl*geo_line(d,0.006 + 0.008 * fronts.y,px) +
            tint * (0.38*geo_line(d + 0.077,0.006,px) + 0.16*geo_bell(d/0.068)));
    }
    let fins = g.layers[5];
    if fins.x > 0.0 {
        let cell = u * 36.0;
        let dx = (fract(cell)-0.5)*0.050;
        let band = spectrum((floor(cell)+0.5)/36.0);
        let rotation = sin(floor(cell) * 1.17 - fins.w * 2.0);
        let tip = window * (0.097 + 0.047 * rotation + 0.13*fins.y) + wave * band * 0.17;
        let stem = smoothstep(0.026,0.049,-axis) * (1.0-smoothstep(-px,px,-axis-tip));
        let cut = abs(dx) + 0.53 * abs(axis + tip) - 0.011;
        light += fins.x * (tint * stem * (0.23*geo_line(dx,0.005,px) + 0.083*geo_bell(dx/0.014))
            + pearl * (0.34 + 0.2*band) * geo_line(cut,0.0029,px));
    }
    let threads = g.layers[6];
    if threads.x > 0.0 {
        let angle = 10.7 * x + threads.w + 0.4 * g.tuning.y * cos(4.0*x);
        for (var i=0; i<3; i++) {
            let phase = angle + f32(i) * 2.0943951;
            let d = axis - (0.052*window + wave * (0.11 + 0.095*threads.y)) * sin(phase);
            let strength = threads.x * (0.43 + 0.27 * cos(phase));
            light += strength * palette(f32(i)*0.5) * (geo_line(d,0.0037,px) + 0.12*geo_bell(d/0.019));
        }
    }
    let wings = g.layers[7];
    if wings.x > 0.0 {
        // Long tapered feathers open outwards in a delayed fan.
        let age = geo_cycle(wings,0.32);
        let ax = abs(x);
        let open = sin(3.14159*age);
        let feather = ax * 23.0 - 5.4*axis*axis - age * 1.43;
        let dx = (fract(feather)-0.5) * 0.043;
        let span = window * ax * open * (0.90 + 0.21 * wings.y);
        let tip = span * (1.0 + 0.15 * sin(0.76 * floor(feather)));
        let reach = abs(axis)/(tip + 0.001);
        let d = abs(dx) - 0.014 * sin(clamp(reach,0.0,1.0)*3.14159);
        let mask = (1.0-smoothstep(0.97,1.05,reach)) * smoothstep(0.02,0.17,reach);
        light += wings.x * open * mask * palette(clamp(reach,0.0,1.0)) *
            (0.35 * geo_line(d,0.0026,px) + 0.18 * geo_bell(dx/0.011));
    }
    return light * edge * (1.0 - smoothstep(0.74, 0.89, abs(q.y)));
}

// Project a three-band current onto a shallow figure eight. The return value
// packs the projected point and its analytic tangent with respect to theta.
fn geo_current(theta: f32, size: vec2f, braid: f32, angle: f32, warp: f32) -> vec4f {
    let bend = 2.0 * theta + warp;
    let twist = 3.0 * theta + angle;
    return vec4f(size.x * cos(theta), size.y * sin(bend) + braid * cos(twist),
                -size.x * sin(theta), 2.0 * size.y * cos(bend) - 3.0 * braid * sin(twist));
}

// One glint and a curved wake per advected cell. Tile along the closed
// current so crossing the branch cut never causes a row of particles to pop.
fn geo_swarm(theta: f32, distance: f32, rows: f32, cols: f32, clock: f32, count: f32) -> f32 {
    let lane = distance * rows;
    let uv = vec2f(theta * (cols / GEO_TAU) - clock + 0.012 * lane * lane, lane);
    let tile = floor(uv);
    let hash = geo_cell(vec2f(tile.x - floor(tile.x / cols) * cols, tile.y));
    let local = fract(uv) - (vec2f(0.27) + 0.46 * hash.xy);
    let factor = 0.65 + 0.80 * hash.y;
    let head = dot(local, local) * 49.0;
    let trail = vec2f((local.x + 0.14) * 5.8, local.y * 14.0);
    let shine = 0.86 / (1.0 + head * head) + 0.19 / (1.0 + dot(trail, trail));
    return shine * factor * smoothstep(0.0, 0.18, count - hash.z);
}

fn flow_field(p: vec2f, px: f32, t: f32) -> vec3f {
    if dot(p, p) > 1.35 { return vec3f(0.0); }
    let q = geo_rot(p, -0.21 + 0.19 * sin(t * 0.16) + 0.17 * sin(g.eye.x));
    let energy = geo_particles();
    let warp = 0.52 * sin(0.28 * t) + 0.12 * sin(g.eye.y);
    var light = vec3f(0.0);
    // Both branches of the main current, the returning stream and the silks.
    for (var j = 0; j < 6; j++) {
        let band = j / 2;
        let layer = g.layers[band];
        if layer.x <= 0.0 { continue; }
        let b = f32(band);
        let side = select(-1.0, 1.0, j % 2 == 0);
        let signal = layer.y;
        let base = layer.w * select(0.47,-0.56,band == 1);
        let lobe = 0.267 + b * 0.031 + 0.063 * signal + 0.039 * sin(0.54 * base);
        let braid = min(0.33, 0.091 + 0.11 * g.tuning.y + 0.041 * signal);
        let size = vec2f(0.759 + 0.019*b + 0.073*signal, lobe);
        let angle = base + b * 2.0943951 + 0.377 * signal;
        let start = side * acos(clamp(q.x / size.x, -1.0, 1.0));
        let n = geo_current(start, size, braid, angle, warp);
        let approx = start + clamp(dot(q - n.xy, n.zw) / max(0.029, dot(n.zw, n.zw)), -0.40, 0.40);
        let m = geo_current(approx, size, braid, angle, warp);
        let theta = approx + clamp(dot(q - m.xy, m.zw) / max(0.029, dot(m.zw, m.zw)), -0.29, 0.29);
        let path = geo_current(theta, size, braid, angle, warp);
        let diff = q - path.xy;
        if dot(diff, diff) > 0.1156 { continue; }
        let tangent = path.zw * inverseSqrt(0.00001 + dot(path.zw, path.zw));
        let radial = dot(diff, vec2f(-tangent.y, tangent.x));
        let depth = 0.52 + 0.31 * sin(theta) + 0.17 * sin(3.0 * theta + angle);
        let join = smoothstep(-0.19, 0.19, side * sin(theta));
        let bound = (1.0 - smoothstep(0.22, 0.34, length(diff))) * geo_bell(dot(diff, tangent) / 0.043);
        let motion = base * 17.0 + 5.4 * layer.z;
        let drift = (0.025 + 0.017 * signal) * sin(5.0 * theta - base + 1.3 * b);
        let curl = 0.012 * sin(11.0 * theta + 24.0 * radial + base) + 0.007 * cos(21.0 * theta - base);
        let lane = radial - drift - curl;
        let cone = 0.041 + depth * 0.035 + 0.026 * signal;
        let density = geo_bell(lane / cone);
        let shade = 0.5 + 0.44 * sin(2.0*theta - 0.63*base + 2.1*b);
        let color = palette(shade);
        let glitter = mix(color, vec3f(1.0), 0.34);
        let gain = layer.x * join * bound * (0.51 + 0.73 * depth + 0.23 * signal);
        if band == 0 {
            let streak = geo_swarm(theta,lane,102.0,149.0,motion,0.72*energy);
            let sparks = geo_swarm(theta,lane-0.024,41.0,74.0,motion*0.58,0.36*energy);
            let wake = geo_line(lane+0.021*sin(8.0*theta+angle),0.0026,px);
            light += gain*density*(color*(0.036 + g.tuning.z*0.055 + 0.92*streak + 0.24*wake)
                + glitter * sparks * 0.72);
        } else if band == 1 {
            let marks = fract(theta * 57.0 / GEO_TAU - motion*0.49);
            let channel = abs(lane) - 0.022 - 0.012*sin(theta*7.0 - base);
            let dashes = smoothstep(0.04,0.61,marks) * (1.0-smoothstep(0.7,1.0,marks));
            light += gain*density*(color*(0.054 + dashes*geo_line(lane,0.009,px))
                 + glitter * 0.27 * geo_line(channel,0.0029,px));
        } else {
            let fold = 0.044 * sin(6.0*theta+base);
            let d = radial - drift;
            let silk = geo_line(abs(d)-abs(fold),0.0024,px) + 0.65*geo_line(abs(d)-abs(1.65*fold),0.0021,px);
            light += gain*density*(color*(0.048 + 0.51*silk) + glitter*0.21*geo_line(d,0.0031,px));
        }
    }
    // Mirror the pools so they turn in opposite directions.
    let pool = vec2f(abs(q.x)-0.479, q.y+sign(q.x)*0.094*sin(warp));
    let r = length(pool);
    let theta = atan2(pool.y, pool.x+0.00001);
    let flies = g.layers[3];
    if flies.x > 0.0 {
        let age = geo_cycle(flies,0.76);
        let orbit = theta - 0.73 * age;
        let d = r - 0.21 - 0.34*age - 0.067*sin(4.0*orbit);
        let swarm = geo_swarm(orbit,d,24.0,39.0,flies.w*4.8 + g.accents.w,0.73*energy);
        let color = palette(0.5 + 0.44 * cos(orbit));
        light += flies.x * (0.81 + 0.83*flies.y) * mix(color,vec3f(1.0),0.36)
            * swarm * geo_bell(d/0.090) * sin(3.14159*age);
    }
    let pools = g.layers[4];
    if pools.x > 0.0 && r < 0.56 {
        let age = geo_cycle(pools,0.53);
        let radius = 0.13 + 0.32*age + 0.051*pools.y;
        let spin = 2.0 * theta + 17.0 * r - 5.6 * age - pools.w;
        let ink = geo_line(0.068*sin(spin),0.005,px);
        let mask = 1.0 - smoothstep(radius*0.52,radius,r);
        let color = palette(0.5 + 0.45*cos(theta + 9.0*r));
        light += pools.x*mask*(color*(0.12 + 0.63*ink) + vec3f(0.41)*geo_bell(r/0.033))
                  * sin(age*3.14159);
    }
    let stones = g.layers[5];
    if stones.x > 0.0 {
        // The bounce leads each ripple by one skip.
        let age = geo_cycle(stones,0.44);
        let dx = q.x + 0.86 - 1.72 * age;
        let level = 0.15 + 0.11 * sin(3.7*q.x + stones.w);
        let lift = abs(sin(3.14159*age*4.0))*(0.21+0.11*stones.y);
        let gem = length(vec2f(dx,q.y-level+lift));
        let cell = (q.x + 0.86)/0.43;
        let index = floor(cell+0.5);
        let delay = 4.0*age - index;
        let ripple = length(vec2f(0.43*(cell-index),2.84*(q.y-level))) - 0.146*delay;
        let skipWeight = smoothstep(0.0,0.09,delay)*(1.0-smoothstep(0.64,1.36,delay));
        light += stones.x * sin(3.14159*age) * (mix(palette(age),vec3f(1.0),0.48) *
            (1.1*geo_line(gem,0.028,px) + 0.52*geo_line(gem-0.037,0.003,px))
            + palette(1.0-age)*skipWeight*(geo_line(ripple,0.008,px)+0.44*geo_line(ripple+0.044,0.005,px)));
    }
    let curtain = g.layers[6];
    if curtain.x > 0.0 {
        let bend = q.x + 0.094*sin(6.0*q.y + curtain.w);
        let path = q.y + 0.13 + 0.18*sin(bend*6.8 - curtain.w);
        let span = 0.17 + 0.17 * curtain.y + 0.084*cos(bend*13.0);
        let ray = geo_bell(4.0*sin(65.0*bend+3.0*sin(11.0*bend)));
        let fold = geo_line(path,0.004,px) + 0.43*geo_line(path-0.027,0.0029,px);
        let fade = smoothstep(-span,0.0,path)*(1.0-smoothstep(0.0,0.078,path));
        let color = palette(0.5+0.49*sin(bend*3.1+curtain.w));
        light += curtain.x*color*(0.33*fold + (0.056 + 0.19*ray)*fade);
    }
    let meteors = g.layers[7];
    if meteors.x > 0.0 {
        let age = geo_cycle(meteors,0.39);
        let h = q.y + 0.36*q.x + 0.116*cos(q.x*3.7 + meteors.w);
        let cell = h * 25.0;
        let rnd = geo_cell(vec2f(floor(cell),4.0));
        let dy = (fract(cell)-0.5) * 0.04;
        let dx = q.x + 1.35 - age*(2.4 + 1.25*rnd.z) - 0.83*rnd.y;
        let d = length(vec2f(dx*0.65,dy));
        let head = geo_line(d,0.005 + 0.004*meteors.y,px);
        let tail = geo_line(dy,0.0031,px) * smoothstep(-0.39,0.0,dx)*(1.0-smoothstep(0.0,0.01,dx));
        light += geo_particles()*meteors.x*sin(age*3.14159) * (mix(palette(rnd.x),vec3f(1.0),0.39)*head
            + palette(rnd.x) * tail * 0.54);
    }
    return light * (1.0 - smoothstep(1.01, 1.15, length(p)));
}
