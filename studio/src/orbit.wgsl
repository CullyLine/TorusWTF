// A layer stores visibility, drive, burst progress and local clock.
// Collapse wrapped angles to the nearest repeat before evaluating a shape.
const ORB_TAU = 6.283185307;

fn orb_sector(a: f32, count: f32) -> f32 {
    return (fract(a * count / ORB_TAU + 0.5) - 0.5) * (ORB_TAU / count);
}

fn orb_line(d: f32, w: f32, px: f32) -> f32 {
    let width = max(0.64 * px, w);
    let u = d / width;
    let core = 1.0 / (1.0 + u * u);
    return (w / width) * (core * core + 0.10 * g.tuning.z / (1.0 + 0.055 * u * u));
}

fn orb_travel(layer: vec4f, rate: f32) -> f32 {
    return select(fract(layer.w * rate), layer.z, layer.z > 0.0);
}

fn orb_tint(phase: f32) -> vec3f {
    return 0.035 + palette(0.5 + 0.48 * sin(phase));
}

// Parameterize the torus by projected azimuth. Process four strands at
// once, correcting line weight by the slope of the projected curve. For
// Vortex the azimuth winds with log radius, bending the braids into arms.
fn orb_weave(r: f32, angle: f32, px: f32, layer: vec4f, counter: bool) -> vec3f {
    let twist = g.tuning.y * 2.0;
    let glow = g.tuning.z;
    let bloom = g.tuning.w > 0.5 && g.tuning.w < 1.5;
    let vortex = g.tuning.w > 1.5;
    let t = layer.w;
    let drive = layer.y;
    let winding = select(0.0, 1.5 + 0.38 * twist, vortex);
    let a = angle + winding * (log(r + 0.09) + 0.22 * t);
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
    spine += 0.082 * drive + 0.09 * layer.z;
    let hue = 2.0 * a + 0.8 * sin(3.0 * a - 0.2 * t) + 1.0 + t * 0.18;
    let fog = exp(-15.0 * (r - spine) * (r - spine));
    var light = palette(0.5 + 0.5 * sin(hue)) * (0.021 * glow * fog);
    let count = select(3, 2, counter);
    for (var i = 0; i < count; i++) {
        let n = f32(i);
        var beta = 3.0 * a + phase + t * 0.32 + n * 2.094395;
        var db = 3.0 + slope;
        var width = 0.212 + 0.028 * sin(4.0 * a - t * 0.3 + n * 1.1);
        var dw = 0.112 * cos(4.0 * a - t * 0.3 + n * 1.1);
        if counter {
            beta = -2.0 * a + 0.5 * phase - t * 0.39 + n * 3.14159 + 0.6;
            db = -2.0 + 0.5 * slope;
        }
        if bloom {
            beta = 6.0 * a + n * 2.094395 + t * 0.32 + phase * 0.4;
            db = 6.0 + 0.4 * slope;
            width = 0.17 + 0.033 * sin(3.0 * a + t * 0.28 + n);
            dw = 0.099 * cos(3.0 * a + t * 0.28 + n);
        }
        if vortex {
            beta = a + n * 2.094395 + t * 0.5 + 0.21 * phase;
            db = 1.0 + 0.21 * slope;
            width = 0.248 + 0.024 * sin(3.0 * a + t * 0.44 + n);
            dw = 0.072 * cos(3.0 * a + t * 0.44 + n);
        }
        width += 0.057 * drive;
        beta += (0.84 * drive + layer.z * 2.1) * select(1.0, -1.0, counter);
        let bend = a * 3.0 + t * 0.46 + n * 1.23;
        let spread = select(select(0.82, 0.41, counter), 0.58, vortex) * (0.78 + 0.22 * twist);
        let tint = palette(0.5 + 0.5 * sin(hue + n * 0.62 + select(0.0, 2.4, counter)));
        let wave = 0.5 + 0.5 * sin(3.0 * a + t * 0.55 + n * 2.47);
        let pulse = (0.19 + 0.85 * wave * wave * wave + 0.24 * drive) * select(1.0, 0.76, counter);
        var threads = vec4f(0.0);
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
            let radial = inv - dr * (winding / (r + 0.09));
            let rr = max(radius * radius, vec4f(0.001));
            let d2 = offset * offset * rr / (rr * radial * radial + dr * dr + vec4f(0.00001));
            let weight = (vec4f(0.16) + 3.9 * rnd * rnd * rnd * rnd) * (vec4f(0.22) + depth * depth * 1.25);
            let lineWidth = max(vec4f(px * 0.52), vec4f(0.00096) + 0.0011 * rnd * rnd);
            let line = inv / (inv + d2 / (lineWidth * lineWidth));
            let halo = 0.11 / (inv + d2 * 11500.0) + 0.0087 / (inv + d2 * 410.0);
            threads += weight * (line * line + glow * halo) / (inv + offset * offset * 5.0);
        }
        light += (tint + vec3f(0.012)) * (pulse * dot(threads, vec4f(1.0)));
    }
    return light * layer.x * smoothstep(0.05, 0.2, r);
}

// In a polar grid each lane carries one particle. Turn the lane itself
// for a corkscrew path, a petal-shaped spray or a falling meteor trail.
fn orb_particles(r: f32, a: f32, px: f32, l: vec4f) -> vec3f {
    let amount = g.detail.x + 2.1 * g.accents.z;
    if amount <= 0.0 {return vec3f(0.0);}
    let t = l.w + g.accents.w;
    var light = vec3f(0.0);
    for (var i = 0; i < 3; i++) {
        let id = f32(i);
        let lanes = 65.0 + 18.0 * id;
        var turn = a + t * (0.08 - 0.09 * id);
        if g.tuning.w > 1.5 { turn = a + 1.8 * log(r + 0.09) + 0.32 * t; }
        let u = fract(turn / ORB_TAU + id * 0.187) * lanes;
        let h = fract(vec3f(0.1721,0.2137,0.1925) * (floor(u) + 36.0 * id + 1.0));
        let seed = fract((h + dot(h,h.yzx + 11.4)) * h.zxy);
        let phase = orb_travel(l, 0.36);
        let age = select(fract(phase + seed.y), 0.18 * seed.y + phase * 0.82, l.z > 0.0);
        let theta = (floor(u) + 0.5) * ORB_TAU / lanes;
        var arc = 0.59 + 0.24 * cos(3.0 * theta + t + id * 2.0944 + 3.8 * age);
        var stretch = 1.0;
        if g.tuning.w > 1.5 {
            arc = (1.18 - age) * (0.58 + 0.57 * seed.z);
            // Cap the angular footprint of trails on low-resolution stages.
            stretch = (3.0 + 4.0 * l.y) * min(1.0, 0.006 / px);
        } else if g.tuning.w > 0.5 {
            arc = 0.19 + 0.14 * cos(6.0 * theta) + age * (0.68 + 0.54 * seed.z);
        } else {
            arc += (age - 0.3) * (0.08 + 0.48 * seed.z);
            stretch = 1.0 + 1.56 * l.y;
        }
        let d = vec2f((fract(u) - 0.5) * ORB_TAU * r / lanes, (r - arc) / stretch);
        let w = max(px * 0.73, 0.0028 + 0.0036 * seed.x);
        let point = 1.0 / (1.0 + dot(d,d) / (w*w));
        let fade = 1.0 - smoothstep(0.74,1.0,age);
        light += (0.22 + orb_tint(6.28 * seed.z)) * (point*point + 0.21*point)
            * fade * (0.65 + 1.8 * seed.x) * (0.32 + l.y);
    }
    return light * amount * l.x;
}

fn helix_details(r: f32, a: f32, px: f32) -> vec3f {
    var light = vec3f(0.0);
    let counter = g.layers[1];
    if counter.x > 0.0 {
        light += orb_weave(r,a,px,counter,true);
    }
    // Ladder rungs contract as the double strand turns edge-on.
    let bonds = g.layers[2];
    if bonds.x > 0.0 {
        let turn = a - 0.12 * bonds.w;
        let delta = orb_sector(turn, 48.0);
        let theta = turn - delta;
        let halfLen = (0.15 + 0.06 * bonds.y) * abs(cos(3.0 * theta + 0.61 * bonds.w));
        let y = r - 0.58 - 0.043 * sin(6.0 * theta + bonds.w);
        let x = delta * r + y * sin(3.0 * theta + bonds.w * 0.61) * 0.09;
        let rod = orb_line(x,0.0035,px) * (1.0 - smoothstep(halfLen,halfLen + 0.01,abs(y)));
        let node = orb_line(length(vec2f(x,abs(y)-halfLen)),0.013,px);
        light += bonds.x * (0.06 + orb_tint(3.0 * theta + 11.0 * y))
            * (rod * 0.42 + node * 1.6) * (0.55 + 0.38 * bonds.y);
    }
    // Three bright packets chase one another with swept, divided tails.
    let charge = g.layers[4];
    if charge.x > 0.0 {
        let u = a - 0.59 * charge.w - 2.0944 * charge.z;
        let tail = orb_sector(u,3.0);
        let bend = 3.0 * a + charge.w;
        let d = (r - 0.58 - 0.21 * cos(bend)) / (1.15 + 0.42 * abs(sin(bend)));
        let core = orb_line(length(vec2f(d,tail*r)),0.035 + 0.012*charge.y,px);
        let wake = exp(-abs(tail)*3.15) * (1.0-smoothstep(0.0,0.07,tail));
        let track = orb_line(d,0.012,px) + 0.74 * orb_line(abs(d)-0.065*tail*tail,0.003,px);
        light += charge.x * ((0.28 + orb_tint(0.6+bend))*core*2.4
            + orb_tint(5.0*tail+bend)*wake*track*(0.8+charge.y));
    }
    let joints = g.layers[5];
    if joints.x > 0.0 {
        let turn = a + 0.19 * joints.w;
        let da = orb_sector(turn, 12.0);
        let wave = sin(3.0*(turn-da) + joints.w*0.45);
        let q = rotate2(vec2f(r - 0.61 - wave * (0.19 + 0.1*joints.y), da*r),
                        0.6*wave + joints.z*1.57);
        let facet = dot(abs(q), vec2f(0.59,1.0)) - 0.052;
        let edges = orb_line(facet,0.0035,px) + 0.54*orb_line(facet + 0.018,0.0022,px);
        let face = (1.0-smoothstep(-0.003,0.003,facet))*select(0.06,0.22,q.x*q.y>0.0);
        light += (orb_tint(2.4*wave)+0.1) * joints.x * (0.95*edges + face);
    }
    let loops = g.layers[6];
    if loops.x > 0.0 && r < 1.04 {
        let u = a + 0.18 * loops.w;
        // A tilted ellipse can reach into either neighbor's sector.
        for (var i = -1; i <= 1; i++) {
            let local = orb_sector(u, 6.0) + f32(i) * (ORB_TAU / 6.0);
            let q = vec2f(r*cos(local)-0.54, r*sin(local));
            let tilt = 0.96 * sin(0.55*loops.w + 2.0*(u-local)) + 0.58*loops.y;
            let warp = rotate2(q, tilt);
            let d = length(warp * vec2f(0.53,1.0)) - (0.142 + 0.038*loops.y);
            let orbit = orb_line(d,0.0034,px) + 0.5 * orb_line(d + 0.025,0.0024,px);
            light += orb_tint(4.0*u + 6.0*r) * loops.x * (0.45+0.46*loops.y) * orbit;
        }
    }
    let coils = g.layers[7];
    if coils.x > 0.0 {
        let age = orb_travel(coils,0.27);
        let phase = a*3.0 + coils.w - age*4.0;
        let radial = r - (0.25 + 0.86*age);
        for (var i=0;i<3;i++) {
            let n = f32(i);
            let turn = phase + n*2.0944 + 0.53*sin(phase*4.0 + n);
            let d = radial - 0.15*cos(turn) - 0.04*sin(10.0*a - coils.w);
            let line = orb_line(d,0.009,px) + 0.49*orb_line(abs(d)-0.032,0.0032,px);
            light += coils.x * orb_tint(2.0*a+n*1.6+3.0*age) * line
                * (0.67 + 0.52*sin(turn)) * (0.62 + 0.42*coils.y);
        }
    }
    return light;
}

fn bloom_details(r: f32, a: f32, px: f32) -> vec3f {
    var light = vec3f(0.0);
    let sepals = g.layers[1];
    if sepals.x > 0.0 {
        let f = orb_sector(a + 0.047*sepals.w + 0.523599,6.0);
        let x = r*cos(f);
        let y = r*sin(f);
        let h = 0.77 + 0.142 * sepals.y;
        let u = clamp((x-0.19)/(h-0.19),0.0,1.0);
        let leaf = abs(y - 0.082*sin(4.1*u+sepals.w*0.36)*u) - 0.138*sin(3.14159*u);
        let mask = smoothstep(0.18,0.22,x)*(1.0-smoothstep(h,h+0.02,x));
        let veins = orb_line(leaf,0.0038,px) + 0.38*orb_line(leaf+0.024,0.0022,px);
        let silk = (0.06+0.048*cos(26.0*u+53.0*y))*(1.0-smoothstep(-0.015,0.01,leaf));
        light += sepals.x * orb_tint(5.3*u+0.21*sepals.w) * mask * (0.53*veins+silk);
    }
    let veins = g.layers[2];
    if veins.x > 0.0 {
        let f = orb_sector(a + 0.047*veins.w,6.0);
        let x = r*cos(f);
        let y = abs(r*sin(f) + 0.041*sin(7.0*r + veins.w*0.7));
        let s = (x-0.18)/(0.49+0.12*veins.y);
        let vein = fract(6.0*s - 10.0*y - 1.3*y*y) - 0.5;
        let midrib = orb_line(y,0.0038,px);
        let branches = orb_line(vein*0.061,0.002,px);
        let width = 0.147*sin(3.14159*clamp(s,0.0,1.0));
        let edge = smoothstep(0.0,0.03,width-y);
        light += veins.x * (orb_tint(13.0*r+veins.w*0.74)+0.08) * edge
            * (0.98*midrib + (0.24+0.29*veins.y)*branches);
    }
    let seeds = g.layers[4];
    if seeds.x > 0.0 && r < 0.46 {
        // Fibonacci-like seed arrangement from two intersecting spiral families.
        let age = orb_travel(seeds,0.46);
        let scale = 0.19 + 0.14 * age + 0.03*seeds.y;
        let u = r / scale;
        let turn = a + 0.36*seeds.w + 0.87*age;
        let family = vec2f(8.0,-13.0)*turn/ORB_TAU + u*vec2f(7.0,4.0);
        let bead = length(fract(family)-0.5);
        let core = orb_line(bead*0.033,0.0072,px);
        let edge = 1.0-smoothstep(0.84,1.0,u);
        light += seeds.x * (orb_tint(6.3*u - seeds.w)+0.12) * (1.37*core+0.046)*edge;
    }
    let dew = g.layers[5];
    if dew.x > 0.0 {
        let turn = a - 0.081*dew.w;
        let f = orb_sector(turn,18.0);
        let group = 0.5+0.5*cos(6.0*(turn-f));
        let q = vec2f(r - 0.63 - 0.19*group - 0.096*dew.y, r*f);
        let size = 0.027 + 0.021*group + 0.012*dew.y;
        let drop = length(q/size);
        let reflection = orb_line(length(q+size*vec2f(0.3,0.44)),0.0085,px);
        let rim = orb_line((drop-0.93)*size,0.0038,px);
        light += dew.x * (orb_tint(group*3.1+dew.w*0.72)+0.11)
            * (1.65*reflection + 0.82*rim + 0.14*(1.0-smoothstep(0.6,1.0,drop)));
    }
    let corolla = g.layers[6];
    if corolla.x > 0.0 {
        let u = a*9.0 - corolla.w*0.83 + 0.19*sin(4.0*a);
        let level = 0.24 + 0.053*corolla.y;
        let x = r - level;
        let leaf = orb_line(x - 0.12*cos(u),0.006,px);
        let lace = orb_line(x - 0.114*cos(u+6.0*x+0.82),0.004,px);
        light += corolla.x * (orb_tint(u+7.0*r)+0.04)
            * (0.72*leaf + 0.43*lace + 0.33*orb_line(x+0.127,0.003,px));
    }
    let wind = g.layers[7];
    if wind.x > 0.0 {
        let age = orb_travel(wind,0.25);
        let turn = a - 0.08*wind.w - age*1.27;
        for (var i = -1; i <= 1; i++) {
            let f = orb_sector(turn,12.0) + f32(i) * (ORB_TAU / 12.0);
            let twist = 2.0*(turn-f) + wind.w*0.52;
            let q = vec2f(r*cos(f) - 0.37 - 0.81*age - 0.1*sin(twist), r*sin(f));
            let petal = rotate2(q,0.94*sin(twist+6.0*age)+age*2.4);
            let d = length(petal * vec2f(0.45,1.0)) - 0.064 - 0.02*wind.y + 0.21*petal.x;
            let edge = orb_line(d,0.004,px) + 0.58*orb_line(d+0.017,0.002,px);
            let face = (0.08+0.05*sin(33.0*petal.x+28.0*petal.y))*(1.0-smoothstep(-0.004,0.005,d));
            light += wind.x * orb_tint(twist+7.0*petal.x) * (0.8*edge + face);
        }
    }
    return light;
}

fn vortex_details(r: f32, a: f32, px: f32) -> vec3f {
    var light = vec3f(0.0);
    let logR = log(r + 0.08);
    let streams = g.layers[1];
    if streams.x > 0.0 {
        let turn = a + 2.8*logR + 0.73*streams.w;
        let f = orb_sector(turn,7.0);
        let drift = 13.0*logR + streams.w*3.2 + 3.0*(turn-f);
        let d = (f + 0.17*sin(drift*0.5 + 1.5*(turn-f)))*r*0.34;
        let jet = orb_line(d,0.005,px) + 0.57*orb_line(d-0.017,0.0023,px);
        let radial = smoothstep(0.13,0.32,r)*(1.0-smoothstep(0.68,1.04,r));
        light += streams.x * orb_tint(turn + 4.0*r) * radial * jet
            * (0.48 + 0.41*cos(drift)) * (0.62 + 0.49*streams.y);
    }
    let ring = g.layers[2];
    if ring.x > 0.0 {
        let d = r - 0.165 - 0.037*ring.y;
        let arcs = 0.5 + 0.5*sin(2.0*a - ring.w*1.64 + 14.0*d);
        let halo = orb_line(d,0.009,px) + 0.23*orb_line(d,0.036,px);
        let fringe = orb_line(d+0.027,0.0024,px) + orb_line(d-0.034,0.003,px);
        light += ring.x * (orb_tint(a + ring.w*0.26)+0.1) * (0.43+0.92*arcs)
            * (halo + 0.47*fringe);
    }
    let collapse = g.layers[4];
    if collapse.x > 0.0 {
        let age = orb_travel(collapse,0.71);
        let turn = a + 0.59*collapse.w + 1.96*logR;
        let radius = 0.13 + 0.97*(1.0-age)*(1.0-age);
        let d = r - radius - 0.035*cos(turn*6.0);
        let facet = 0.5 + 0.5*cos(turn*24.0);
        let leading = orb_line(d,0.011,px) + 0.52*orb_line(d-0.058,0.005,px);
        let wash = exp(-7.6*abs(d)) * smoothstep(0.0,0.06,d);
        light += collapse.x * orb_tint(turn+age*3.0) * (0.52+0.39*collapse.y)
            * (leading + wash*0.32*facet*facet);
    }
    let forks = g.layers[5];
    if forks.x > 0.0 {
        let u = a - 0.75*forks.w + 1.21*logR;
        let local = orb_sector(u,5.0);
        let arc = 4.0*(u-local)+forks.w*6.0+forks.z*7.0;
        let bend = 0.14*sin(r*22.0+arc) + 0.036*cos(r*83.0-arc) + 0.018*sin(r*155.0+arc);
        let d = (local+bend)*r*0.35;
        let split = max(0.0,r-0.39)*0.22;
        let arcLight = orb_line(d,0.0042,px) + 0.54*orb_line(d+split,0.0023,px)
                     + 0.42*orb_line(d-0.74*split,0.002,px);
        let mask = smoothstep(0.13,0.22,r)*(1.0-smoothstep(0.52,0.88+0.1*forks.y,r));
        light += forks.x * (orb_tint(6.5*r+0.5*arc)+0.22) * arcLight * mask;
    }
    let disk = g.layers[6];
    if disk.x > 0.0 {
        let u = a + 1.41*disk.w + 2.0*logR;
        let mid = r - 0.75 - 0.066*cos(2.0*u)-0.055*disk.y;
        let bands = fract(47.0*mid + 0.31*cos(u*3.0)) - 0.5;
        let streak = orb_line(bands*0.0213,0.0023,px) * (0.53+0.45*sin(3.0*u-24.0*mid));
        let envelope = exp(-mid*mid*41.0)*(0.59+0.39*sin(a*2.0+disk.w*0.33));
        light += disk.x * orb_tint(1.6*logR+u) * (0.055+0.29*streak)*envelope*(0.53+disk.y);
    }
    let hole = g.layers[7];
    if hole.x > 0.0 {
        let age = orb_travel(hole,0.32);
        let travel = hole.w*0.41 + age*1.72;
        let warp = a + 1.09*logR + travel;
        let depth = 3.1*logR - 3.0*travel + 0.18*cos(4.0*warp);
        let ribs = orb_line((fract(depth)-0.5)*r*0.33,0.005,px);
        let spokes = orb_line(orb_sector(warp,24.0)*r,0.0031,px);
        let nodes = ribs*spokes;
        let front = smoothstep(0.055,0.19,r)*(1.0-smoothstep(0.85,1.22,r));
        light += hole.x * (orb_tint(3.0*logR - 2.0*travel)+0.038)
            * (0.63*ribs+0.42*spokes+1.2*nodes)*front*(0.43+0.41*hole.y);
    }
    return light;
}

fn field(p: vec2f, px: f32, t: f32) -> vec3f {
    let r = length(p);
    if r < 0.03 || r > 1.32 { return vec3f(0.0); }
    let a = atan2(p.y,p.x);
    var light = vec3f(0.0);
    if g.layers[0].x > 0.0 {
        light += orb_weave(r,a,px,g.layers[0],false);
    }
    if g.layers[3].x > 0.0 {
        light += orb_particles(r,a,px,g.layers[3]);
    }
    switch i32(g.tuning.w) {
        case 0: { light += helix_details(r,a,px); }
        case 1: { light += bloom_details(r,a,px); }
        default: { light += vortex_details(r,a,px); }
    }
    let fade = smoothstep(0.03,0.085,r) * (1.0-smoothstep(1.02,1.32,r));
    return light * fade * fade;
}
