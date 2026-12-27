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

// Orthographic ring. Solve the closest point on its inclined spine, then
// recover the visible tube normal and the angular coordinates of its braids.
fn torus_field(p: vec2f, px: f32, t: f32) -> vec3f {
    let kick = min(g.audio.w, 1.0);
    let bass = min(g.audio.x, 1.0);
    let snare = min(g.beat.x, 1.0);
    let phase = t * 0.53 + g.travel.z * 0.67 + g.travel.x * 0.28;
    let roll = 0.28 + 0.21 * sin(0.16 * t) + 0.12 * sin(g.eye.x) + 0.089 * snare;
    let scale = vec2f(1.0 + 0.103 * kick, 1.0 - 0.16 * kick);
    let q = geo_rot(p, roll) / scale;
    let r = length(q);
    if r < 0.10 || r > 1.12 { return vec3f(0.0); }
    let pitch = 0.63 + 0.156 * sin(t * 0.23) + 0.09 * sin(g.eye.y) + 0.09 * g.mood.x;
    let tilt = cos(pitch);
    let major = 0.604 + 0.021 * bass + 0.018 * sin(phase * 0.51) - 0.021 * g.mood.x;
    let axes = vec2f(major, major * tilt);
    var a = atan2(q.y / tilt, q.x);
    for (var k = 0; k < 2; k++) {
        let direction = vec2f(cos(a), sin(a));
        let center = axes * direction;
        let tangent = axes * vec2f(-direction.y, direction.x);
        let error = q - center;
        a += clamp(dot(tangent, error) / max(0.07, dot(tangent, tangent) + dot(error, center)), -0.26, 0.26);
    }
    let dir = vec2f(cos(a), sin(a));
    let outward = normalize(dir / axes);
    let crossWave = sin(2.0 * a - phase);
    let swell = (0.013 + 0.043 * snare + 0.024 * g.mood.z) * sin(3.0 * a + phase);
    let signedR = dot(q - axes * dir, outward) - swell - 0.027 * crossWave * g.audio.y;
    let tube = 0.151 + 0.014 * sin(phase * 0.54) + 0.029 * bass + 0.033 * kick;
    let gap = abs(signedR) - tube;
    let u = clamp(signedR / tube, -1.0, 1.0);
    let v = sqrt(max(0.0, 1.0 - u * u));
    let phi = asin(u) + sin(pitch) * dir.y;
    let tangentZ = cos(a) * sin(pitch);
    let normal = normalize(vec3f(outward * u + vec2f(outward.y, -outward.x) * v * tangentZ,
                                  v * sqrt(max(0.0, 1.0 - tangentZ * tangentZ))));
    let lamp = normalize(vec3f(-0.7, -0.63, 0.81));
    let diff = 0.50 + 0.50 * dot(normal, lamp);
    let reflected = reflect(vec3f(0.0, 0.0, -1.0), normal);
    let glint = geo_bell((reflected.y + 0.41 * reflected.x + 0.31) / 0.077);
    let hue = 0.5 + 0.46 * sin(a - 0.31 * phase + 0.9 * u);
    let tint = palette(hue);
    let silver = mix(tint, vec3f(1.0), 0.26);
    var surface = tint * (0.035 + 0.19 * diff * diff + 0.12 * (1.0 - v));
    surface += silver * glint * (0.14 + 0.14 * g.beat.w);
    let wr = max(px / (tube * max(v, 0.16)), 0.005);
    let bend = (0.21 + 0.84 * g.tuning.y) * crossWave + 0.52 * snare * sin(3.0 * a + phase);
    // Opposing hands travel at separate rates. A soft occlusion edge at each
    // crossing gives the plait a distinct over-under rhythm.
    for (var hand = 0; hand < 2; hand++) {
        let right = hand == 0;
        let signH = select(-1.0, 1.0, right);
        let carrier = select(g.travel.w * 0.46 + g.travel.y * 0.24, g.travel.z * 0.8 + g.travel.x * 0.34, right);
        let braid = phi + signH * (2.0 * a + 0.54 * phase + carrier) + bend + 0.32 * g.audio.y;
        let lane = fract(braid * (7.0 / GEO_TAU) + 0.5) - 0.5;
        let border = abs(lane) - 0.115;
        let metal = palette(0.5 + 0.48 * sin(a + signH * 1.7 + 0.4 * phase));
        let edge = mix(metal, vec3f(1.0), 0.31);
        let light = 0.45 + 0.26 * sin(a * 4.0 + signH * 2.0 * phi + phase) + 0.13 * g.audio.z;
        let highlight = geo_line(border, 0.017, wr);
        let cover = 1.0 - smoothstep(-wr, wr, border);
        surface *= 1.0 - 0.59 * geo_bell((border - 0.025) * 12.0);
        surface = mix(surface, metal * (0.12 + 0.35 * light) + edge * 0.084 * sin(28.0 * lane), cover);
        surface += edge * (light * highlight + 0.095 * geo_line(lane, 0.017, wr));
        // Traveling cuts catch one light at a time as the torus turns.
        let tick = fract(a * (23.0 / GEO_TAU) + 0.29 * signH * sin(3.0 * a) - carrier - t * signH * 0.82) - 0.5;
        let gem = length(vec2f(lane, tick));
        let sparkle = geo_line(gem, 0.024 + 0.028 * g.beat.y, wr);
        surface += edge * sparkle * (0.39 + 0.23 * g.mood.w);
    }
    let contour = geo_line(gap, 0.0027, px);
    let body = surface * (1.0 - smoothstep(-px, px, gap));
    var ambient = tint * g.tuning.z * 0.065 * geo_bell(gap / 0.051);
    // A tilted grain ring outside the metal skin responds to the hat.
    let orbitA = a * 32.0 / GEO_TAU - g.travel.w * 0.83 - t * 0.42;
    let grainD = gap - 0.042 - 0.027 * sin(5.0 * a - phase) - 0.022 * g.beat.y;
    let bead = length(vec2f(grainD, (fract(orbitA + 0.5) - 0.5) * 0.14));
    ambient += silver * (0.36 * geo_line(bead, 0.0039 + 0.002 * g.audio.z, px) + 0.065 * geo_line(grainD, 0.0014, px));
    return (body + 0.43 * silver * contour + ambient) * smoothstep(0.10, 0.18, r);
}

// Signed PCM forms the front cut of a folded sheet. The far contours are
// spatial slices of that same signal, so the waveform has no frame-rate lag.
fn waveform(p: vec2f, px: f32, t: f32) -> vec3f {
    let phase = t * 0.63 + 0.62 * g.travel.w + 0.26 * g.travel.y;
    let q = geo_rot(p, -0.056 + 0.054 * sin(t * 0.29) + 0.043 * g.beat.x);
    let x = q.x / (0.856 + 0.047 * g.audio.w);
    if abs(x) >= 1.0 || abs(q.y) > 0.81 { return vec3f(0.0); }
    let u = 0.5 + 0.5 * x;
    let window = sqrt(max(0.0, 1.0 - x * x));
    let edge = 1.0 - smoothstep(0.93, 1.0, abs(x));
    let amplitude = clamp(g.detail.y, 0.0, 3.0);
    let left = sample_wave(max(0.0, u - 0.008));
    let right = sample_wave(min(1.0, u + 0.008));
    let pcm = sample_wave(u) * 0.60 + 0.2 * (left + right);
    let band = spectrum(u);
    let rise = (0.133 + 0.047 * g.audio.x + 0.036 * g.audio.w) * window * amplitude;
    let front = clamp(pcm * rise, -0.27, 0.27);
    let slope = min(8.0, abs(right - left) * rise * 36.5);
    let projected = inverseSqrt(1.0 + slope * slope);
    let arch = (0.085 + 0.059 * g.audio.y) * sin(4.9 * x - phase)
             + (0.047 + 0.033 * g.mood.z) * cos(8.9 * x + 1.3 * phase)
             - 0.078 * g.audio.w + 0.069 * x * g.beat.x;
    let axis = q.y - window * arch * min(amplitude, 1.3);
    let depth = window * (0.117 + 0.073 * g.mood.z + 0.067 * g.audio.x + 0.041 * band);
    let hue = 0.5 + 0.42 * x + 0.069 * sin(phase + x * 6.0);
    let tint = palette(hue);
    let pearl = mix(tint, vec3f(1.0), 0.37);
    var light = tint * (0.033 + 0.086 * g.tuning.z) * geo_bell((axis - front) / (depth + 0.035));
    let swirl = 5.4 * x + phase + 1.27 * g.tuning.y;
    let wavelet = sample_wave(clamp(u + 0.027, 0.0, 1.0)) * rise * 0.29;
    for (var j = 1; j <= 14; j++) {
        let z = f32(j) / 14.0;
        let trace = mix(front, wavelet, z) + depth * z * (sin(swirl + z * 2.58) - 0.71);
        let d = (axis - trace) * mix(projected, 0.84, z);
        let strand = mix(tint, palette(1.0 - hue), z);
        let spark = abs(fract(27.0 * x + z * 8.0 - 1.84 * phase) - 0.5);
        let glitter = geo_bell(spark / 0.063) * (0.096 + 0.20 * g.beat.y);
        light += strand * (0.082 + 0.084 * z + glitter) * geo_line(d, 0.00165, px);
    }
    // A narrow bevel keeps the source trace legible above the translucent fan.
    let thickness = max(0.005, window * (0.025 + 0.016 * band + 0.013 * g.audio.x));
    let signedD = (axis - front) * max(0.56, projected);
    let rim = abs(signedD) - thickness;
    let cut = smoothstep(-0.66, 0.59, signedD / thickness);
    let spec = geo_bell((signedD / thickness + 0.47) * 6.2);
    let body = tint * (0.27 - 0.19 * cut) + pearl * (0.195 * spec);
    light = mix(light, body, (1.0 - smoothstep(-px, px, rim)) * 0.91);
    light += pearl * (0.39 + 0.16 * g.beat.z) * geo_line(rim, 0.0027, px);
    light += tint * (0.27 * geo_line(signedD, 0.0017, px) + g.tuning.z * 0.083 * geo_bell(rim / 0.024));
    return light * edge * (1.0 - smoothstep(0.69, 0.81, abs(q.y)));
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
    let kick = min(g.audio.w, 1.0);
    let snare = min(g.beat.x, 1.0);
    let energy = clamp(g.detail.x, 0.0, 2.0);
    let base = t * 0.39 + 0.51 * g.travel.w + 0.42 * g.travel.z;
    let warp = 0.52 * sin(0.71 * base) + 0.17 * g.beat.w + 0.12 * sin(g.eye.y);
    let lobe = 0.264 + 0.046 * g.mood.z + 0.058 * g.audio.x + 0.039 * sin(0.54 * base);
    let braid = min(0.36, 0.113 + 0.121 * g.tuning.y + 0.078 * snare - 0.076 * min(g.mood.y, 1.0));
    let flow = t * 5.7 + g.travel.x * 1.85 + g.travel.w * 7.8 + g.travel.z * 5.7;
    var light = vec3f(0.0);
    // Front and back branches of each of the three band currents.
    for (var j = 0; j < 6; j++) {
        let band = j / 2;
        let b = f32(band);
        let side = select(-1.0, 1.0, j % 2 == 0);
        let signal = min(1.0, g.audio[band]);
        let size = vec2f(0.766 - 0.053 * g.mood.x + 0.042 * signal +
                          select(0.0, 0.117 * kick, band == 0) + select(0.0, 0.093 * snare, band == 1), lobe);
        let angle = base + b * 2.0943951 + 0.226 * g.travel.y + 0.377 * signal;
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
        let motion = flow * (0.78 + b * 0.13);
        let drift = (0.025 + 0.032 * g.audio.y) * sin(5.0 * theta - base + 1.3 * b);
        let curl = 0.012 * sin(11.0 * theta + 24.0 * radial + base) + 0.007 * cos(21.0 * theta - base);
        let lane = radial - drift - curl;
        let cone = 0.039 + depth * 0.035 + 0.026 * signal;
        let density = geo_bell(lane / cone);
        let streak = geo_swarm(theta, lane, 110.0, 156.0, motion, 0.65 * energy);
        let sparks = geo_swarm(theta, lane - 0.028, 43.0, 77.0, motion * 0.61, 0.34 * energy + 0.18 * g.beat.y);
        let wake = geo_line(lane + 0.021 * sin(8.0 * theta + angle), 0.0023, px);
        let color = palette(clamp(0.092 + b * 0.405 + 0.088 * sin(4.0 * theta - base), 0.0, 1.0));
        let glitter = mix(color, vec3f(1.0), 0.38);
        let body = color * (0.023 + g.tuning.z * 0.042 + 0.72 * streak + 0.18 * wake);
        let particle = glitter * sparks * (0.65 + 0.29 * g.beat.y + 0.33 * g.mood.w);
        light += (body + particle) * (density * join * bound * (0.45 + 0.80 * depth + 0.25 * signal));
    }
    return light * (1.0 - smoothstep(1.01, 1.15, length(p)));
}
