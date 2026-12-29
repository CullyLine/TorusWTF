fn sky_seed(p: vec2f) -> vec3f {
    var h = fract(floor(p).xyx * vec3f(0.1031, 0.11369, 0.13787));
    h += vec3f(dot(h, h.yzx + vec3f(17.71)));
    return fract((h.xxy + h.yzz) * h.zyx);
}

// Density fades individual objects in or out at stable coordinates.
// A performance route can thin a field without resizing or moving it.
fn sky_fill(seed: f32) -> f32 {
    return smoothstep(0.0, 0.15, g.sky.x - 1.49*seed);
}

fn dust(p: vec2f, t: f32, px: f32) -> f32 {
    let seed = sky_seed(p);
    let d = (fract(p) - (vec2f(0.17) + seed.xy * 0.66)) / max(px, 0.012);
    let blink = 0.62 + 0.38 * sin(seed.x * 51.0 + t * (0.4 + seed.y));
    let power = seed.z * seed.z * seed.z;
    let fade = smoothstep(0.0, 0.1, g.sky.x - 0.87*seed.x);
    let extra = 0.4*max(0.0, g.sky.x - 1.0);
    return fade * blink * mix(power, 1.0, extra) * power / (1.0 + 1.7 * dot(d,d));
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
    let edge = length(warp * vec2f(0.85, 1.33)) - 0.776 - 0.026 * g.sky_drive.x;
    let contour = 2.22 * edge + 0.56 * textureSum + 0.82 * (b - 0.5);
    let veil = 0.57 / (1.0 + (6.8 / g.sky.x) * contour * contour);
    let wisp = 0.85 / (1.0 + 162.0 * contour * contour);
    let haze = (0.083 + 0.29 * smoothstep(-0.63, 0.66, textureSum)) * (0.37 + 1.05 * a);
    let hue = 0.5 + 0.48 * sin(dot(p, vec2f(1.97, 1.24)) + a + 0.77 * textureSum + t * 0.07);
    return sqrt(palette(hue)) * (haze * (0.035 + veil + wisp) * (1.0 + 0.13 * g.sky_drive.x));
}

fn sky_aurora(p: vec2f, camera: vec2f) -> vec3f {
    // Depth comes from two curtains with independently drifting folds.
    var light = vec3f(0.0);
    for (var i = 0; i < 2; i++) {
        let far = i == 1;
        let k = 1 - i;
        let eye = p + camera * select(1.25, 0.65, far);
        let t = g.sky_time[k];
        let wind = t * select(0.18, -0.11, far);
        let x = eye.x + 0.23 * eye.y + 0.083 * eye.y * eye.y;
        let curve = 0.14 * sin(2.74 * x + wind) + 0.069 * cos(5.62 * x - wind);
        let d = eye.y + 0.53 + curve + select(0.0, 0.21, far) - 0.051 * g.sky_drive[k];
        let fold = x * 4.9 + sin(6.3 * x + wind) * 0.44 + 0.26 * wind;
        let ray = sky_noise(vec2f(fold * 2.1, wind)) * 0.68 + sky_noise(vec2f(fold * 11.1, wind)) * 0.32;
        let radial = d + 0.094 * sin(fold * 1.67 - wind);
        let veil = exp(-abs(radial) * select(4.25, 20.0, radial > 0.0));
        let fringe = 1.0 / (1.0 + 490.0 * radial * radial);
        let hue = clamp(select(0.04, 0.73, far) - 0.54 * radial + 0.11 * sin(x + wind), 0.0, 1.0);
        let rays = ray * smoothstep(0.0, 0.18, g.sky.x - 0.92*(1.0-ray));
        let radiance = (0.20 * veil + 0.092 * fringe) * (0.14 + 1.52 * rays) * select(1.0, 0.57, far);
        light += g.sky_mix[k] * (1.0 + 0.43 * g.sky_drive[k]) * sqrt(palette(hue)) * radiance;
    }
    return light;
}

// Work in units of the short screen axis. A layer's clock changes its
// motion, while its own envelope controls presence and energy.
fn sky_gain() -> vec3f {
    return g.sky_mix.xyz * (1.0 + g.sky_drive.xyz * vec3f(0.28, 0.49, 0.77));
}

fn sky_ridge(d: f32, width: f32) -> f32 {
    let x = d / width;
    return 1.0 / (1.0 + x*x);
}

fn sky_ink(hue: f32) -> vec3f {
    return sqrt(palette(clamp(hue, 0.0, 1.0)));
}

fn sky_gravity(p: vec2f) -> vec2f {
    // Pull the lookup inwards as the impulse passes. The sampled particles
    // move outwards, then settle back onto their original trajectories.
    let r = length(p);
    let phase = g.sky_drive.w;
    let ripple = sky_ridge(r - 2.6 * phase, 0.29) * (1.0 - phase);
    return p * (1.0 - g.sky_mix.w * (0.063 + 0.28 * ripple) / (0.8 + 0.31*r));
}

fn sky_particles(p: vec2f, px: f32, density: f32) -> vec3f {
    let t = g.sky_time.z;
    let q = sky_gravity(p) * density;
    let w = px * density * (1.0 + 0.42*g.sky_drive.z);
    let fine = dust(q*32.0, t, w*28.0);
    let coarse = dust(q*14.0, t, w*25.0);
    return sky_gain().z * (fine*vec3f(0.67,0.78,0.95) + coarse*sky_ink(0.21));
}

// Fold each wheel into mirrored wedges with two interlaced arcs. Widths
// are bounded by a pixel so fine etchings survive a flight through the scene.
fn sky_lotus(p: vec2f, cam: vec2f, px: f32) -> vec3f {
    let gain = sky_gain();
    var color = vec3f(0.0);
    for (var i = 0; i < 2; i++) {
        let lace = i == 1;
        let t = g.sky_time[i];
        let q = p + cam * select(0.5, 1.29, lace);
        let r = length(q);
        let span = select(0.78539816, 0.39269908, lace);
        let a = atan2(q.y, q.x + 0.000001) + t * select(0.043, -0.029, lace);
        let theta = abs(fract(a / span + 0.5) - 0.5) * span;
        let wedge = rotate2(vec2f(r, 0.0), theta);
        let breathe = 0.033*sin(t*0.51) + 0.055*g.sky_drive[i];
        let tip = select(1.39, 1.12, lace) + breathe;
        let arc = length(wedge - vec2f(0.83, -0.32)) - length(vec2f(tip-0.83, 0.32));
        let radial = r - tip;
        let braid = min(abs(arc), abs(abs(arc)-0.026));
        let cell = abs(fract((theta/span)*8.0 + 0.5)-0.5);
        let beads = length(vec2f(radial+0.049, cell*span*0.16));
        let width = max(0.0028, px*0.82) * (0.64+0.36*g.sky.x);
        let rails = sky_ridge(abs(radial)-0.018, width) + sky_ridge(beads, 1.6*width);
        let iris = sky_ridge(braid, width) + 0.27*sky_ridge(arc, 0.03);
        // Outer petal surrounding the smaller rosette.
        let rim = length(wedge - vec2f(1.42, 0.0)) - (0.42 + 0.064*cos(3.0*theta/span+t*0.16));
        let shell = abs(rim);
        let outer = smoothstep(1.0,1.5,g.sky.x)*sky_ridge(shell-0.073,width);
        let scallop = sky_ridge(shell-0.019, width)*smoothstep(0.22,0.81,g.sky.x) + outer;
        let inlay = (1.0-smoothstep(-0.06,0.0,rim)) * (0.04+0.025*cos(84.0*rim));
        let shade = sky_ink(0.5 + 0.47*cos(4.0*r+f32(i)*2.4+t*0.19));
        color += gain[i]*shade*(0.29*iris + 0.24*rails + 0.19*scallop + inlay);
    }
    let q = sky_gravity(p + 1.62*cam);
    let angle = atan2(q.y, q.x+0.000001) + 0.062*g.sky_time.z;
    let r = length(q);
    let delta = (fract(angle*3.81971863+0.5)-0.5)*0.26179939;
    let band = 1.38 + 0.18*cos(8.0*angle) + g.sky_drive.z*0.10;
    let pearl = length(vec2f(r-band, r*delta));
    let glow = sky_ridge(pearl, 0.012) + 0.19*sky_ridge(pearl, 0.053);
    return color + gain.z * (0.17+sky_ink(0.13)) * (0.74*glow + 0.17*sky_ridge(pearl-0.034,0.003));
}

// Advect a broad palette wash and a second, independently moving set of
// caustics. Offsetting the phase per octave avoids obvious repeating tiles.
fn sky_cosmos(p: vec2f, cam: vec2f, px: f32) -> vec3f {
    let gain = sky_gain();
    var cloud = vec3f(0.0);
    for (var i=0; i<2; i++) {
        let fine = i==1;
        let t = g.sky_time[i] * select(0.14, -0.19, fine);
        var q = (p + cam*select(0.57,1.31,fine)) * select(1.22,1.61,fine);
        let curl = 0.65 + 0.1*g.sky_drive[i];
        for (var j=0; j<4; j++) {
            let f = 1.0 + f32(j);
            let wave = sin(q.yx*(1.34*f) + vec2f(t*0.73,-t) + vec2f(1.4,3.1)*f);
            q += curl * wave/f;
        }
        let seam = sin(q.y*2.05 + 0.76*q.x + 0.18*t);
        let wisps = sky_noise(q*12.0 + vec2f(1.25,t));
        let ribbon = sky_ridge(seam-0.24+0.046*wisps, 0.055);
        let silk = 0.5 + 0.5*cos(19.0*seam + 1.2*wisps);
        let wash = (0.17+0.29*wisps)*(0.19+sky_ridge(seam,0.41*g.sky.x));
        let thread = (0.16+0.23*silk)*ribbon + 0.067*silk*silk*g.sky.x;
        cloud += gain[i]*select(wash, thread, fine)*sky_ink(0.49+0.5*sin(q.x+q.y+f32(i)*2.7));
    }
    return cloud + sky_particles(p+1.72*cam,px,1.0)*1.27;
}

// A smoothly displaced triangular grid keeps neighbouring junctions
// connected even as they drift. Signals run along its three edge families.
fn sky_neural(p: vec2f, cam: vec2f, px: f32) -> vec3f {
    let gain = sky_gain();
    var network = vec3f(0.0);
    for (var i=0; i<2; i++) {
        let near = i==1;
        let t = g.sky_time.x * 0.24;
        let scale = select(6.6, 3.72, near);
        let w = max(px * scale * 0.75, 0.011);
        let q = rotate2(p+cam*select(0.38,1.35,near),select(-0.19,0.42,near))*scale;
        let bent = q + 0.32*sin(q.yx*1.7+t) + 0.18*cos(q*2.1-0.63*t);
        let uv = vec2f(bent.x + bent.y*0.5, bent.y);
        let cell = abs(fract(uv+0.5)-0.5);
        let diagonal = abs(fract(uv.x-uv.y+0.5)-0.5)*0.82;
        let wire = min(diagonal,min(cell.x,cell.y));
        let ion = 0.5+0.5*sin(3.1*q.x+1.6*q.y-2.0*g.sky_time.y);
        let phase = fract(dot(uv,vec2f(0.29,0.58)) - 0.36*g.sky_time.y);
        let bolt = sky_ridge(phase-0.5,0.039);
        let line = sky_ridge(wire,w);
        let node = length(cell);
        let n = sky_ridge(node,0.036+0.018*ion);
        let shade = sky_ink(0.45+0.43*cos(0.5*q.x-0.24*q.y+t));
        let trace = shade * (0.21*line+0.059*sky_ridge(wire,0.062));
        let spark = (0.12+sky_ink(0.9-0.8*ion)) * (line*bolt*0.63+n*(0.25+0.63*ion));
        network += select(0.46*g.sky.x,1.0,near) * (gain.x*trace+gain.y*spark);
    }
    return network + sky_particles(p+1.64*cam, px, 0.76)*1.09;
}

// Three scales of gothic arches recede behind a circular stained-glass
// window. Each arch contains another pair of smaller vaults.
fn sky_cathedral(p: vec2f, cam: vec2f, px: f32) -> vec3f {
    let gain = sky_gain();
    var light = vec3f(0.0);
    let wind = g.sky_time.x * 0.065;
    for (var i=0; i<3; i++) {
        let z = f32(i);
        let s = exp2(z-0.63);
        let cover = smoothstep(0.0,0.3,g.sky.x-0.3*z);
        let drift = vec2f(sin(wind+z)*0.063,cos(wind+z)*0.09);
        let q = (p + cam*(1.46-0.54*z)+drift)*s;
        let x = abs(fract(q.x*0.5+0.5)-0.5)*2.0;
        let y = q.y + 0.05;
        let arch = length(vec2f(x+0.38,min(y,0.0))) - 1.32;
        let lancet = length(vec2f(abs(x-0.47)+0.23,min(y-0.075,0.0))) - 0.64;
        let pilaster = min(abs(arch),abs(lancet));
        let w = max(0.006,px*s*0.75);
        let rim = sky_ridge(pilaster,w) + 0.62*sky_ridge(pilaster-0.052,w);
        let facet = sky_ridge(pilaster-0.025,0.051);
        let stone = (0.046+0.115*facet)*(0.57+0.41*cos(104.0*pilaster));
        let tint = sky_ink(0.49+0.46*cos(q.y*2.4+z*1.21+wind));
        light += gain.x*cover*tint*(0.32*rim+stone)/(1.0+z*0.68);

        let center = vec2f(x, y+0.63);
        let r = length(center);
        let theta = atan2(center.y,center.x+0.000001) + g.sky_time.y*0.088;
        let rose = r - 0.171 - 0.077*cos(8.0*theta);
        let rim2 = sky_ridge(r-0.29,w) + sky_ridge(rose,w*1.5);
        let pane = (1.0-smoothstep(0.24,0.29,r))*(0.5+0.5*sin(16.0*theta));
        let glass = sky_ink(0.5+0.49*sin(8.0*theta+z+8.0*r));
        light += gain.y*cover*glass*(0.24*pane+0.36*rim2)/(1.0+0.43*z);
    }
    let flecks = p+1.67*cam+vec2f(0.0,0.034*g.sky_time.z);
    return light + sky_particles(flecks,px,1.0);
}

// Warp the far star field through an Einstein ring. A second image of
// the disk wraps around the upper and lower limbs of the shadow.
fn sky_horizon(p: vec2f, cam: vec2f, px: f32) -> vec3f {
    let gain = sky_gain();
    let q = rotate2(p+0.62*cam, 0.26+0.059*sin(0.16*g.sky_time.x));
    let r = max(0.015, length(q));
    let theta = atan2(q.y,q.x+0.000001);
    let radius = 0.772 + 0.037*g.sky_drive.x + 0.013*sin(theta*3.0-0.41*g.sky_time.x);
    let d = r-radius;
    let limb = sky_ridge(d, max(0.006,px)) + 0.43*sky_ridge(d,0.035);
    let halo = sky_ridge(d-0.09,0.176) + 0.13*sky_ridge(d+0.076,0.01);
    let corona = 0.53+0.37*cos(theta-1.04+0.32*sin(g.sky_time.x));
    var light = gain.x*sky_ink(0.73+0.26*cos(theta))*(0.53*limb+0.32*halo)*corona;
    let clock = 0.46*g.sky_time.y;
    let lens = q * (1.0-0.597/(r*r));
    let bend = max(0.0, 1.0-0.82*abs(q.x));
    let arc = abs(lens.y) - (0.047+0.18*bend);
    let outer = length(vec2f(lens.x, lens.y*3.92));
    let azimuth = atan2(lens.y*3.92,lens.x+0.00001);
    let flow = outer*28.0 + 4.0*azimuth - clock*4.0;
    let gas = sky_noise(vec2f(outer*22.0-0.42*clock,sin(azimuth+clock)*6.0));
    let threads = (0.61+0.25*cos(flow+3.0*gas)+0.3*gas);
    let belt = sky_ridge(arc,0.035) + 0.44*sky_ridge(arc,0.18*g.sky.x);
    let disk = belt*threads*(0.89-0.29*q.x)*smoothstep(0.61,0.8,r);
    light += gain.y * (sky_ink(0.08+0.54*gas)+vec3f(0.1))*0.56*disk;
    let stars = sky_particles(lens+cam*0.38,px,1.0);
    return light + stars*smoothstep(0.71,0.98,r)*1.47;
}

// One freely swimming bell per staggered cell. Its cap and tendrils
// share the same anchor so performers can reveal either layer at will.
fn sky_tide(p: vec2f, cam: vec2f, px: f32) -> vec3f {
    let gain = sky_gain();
    var light = vec3f(0.0);
    for (var i=0; i<2; i++) {
        let near = i==1;
        let s = select(1.61,0.91,near);
        let drift = vec2f(0.08*sin(g.screen.w*0.2),g.screen.w*select(0.045,0.092,near));
        let grid = (p+cam*select(0.47,1.32,near))*s + drift;
        let seed = sky_seed(grid+vec2f(31.0,19.0));
        let center = vec2f(0.5,0.35)+vec2f(0.19,0.08)*(2.0*seed.xy-1.0);
        let body = (fract(grid)-center)/(0.63+seed.z*0.36);
        let breathe = 0.5+0.5*sin(g.sky_time.x*1.38+seed.x*6.28);
        let spread = 0.18 + 0.046*breathe + 0.025*g.sky_drive.x;
        let cap = body/vec2f(spread,0.21-0.039*breathe);
        let radius = length(cap);
        let angle = atan2(cap.y,cap.x+0.00001);
        let ribs = 0.5+0.5*cos(12.0*angle+3.0*radius);
        let rim = cap.y - 0.036*cos(cap.x*18.0);
        let profile = 1.0-smoothstep(0.91,1.1,radius);
        let shell = sky_ridge(radius-0.96,0.035) * (1.0-smoothstep(0.0,0.16,rim));
        let gills = sky_ridge(rim,0.045) + sky_ridge(radius-0.47,0.16)*0.52;
        let inside = (0.24 + 0.29*ribs + gills)*profile*(1.0-smoothstep(0.0,0.17,cap.y));
        let membrane = 0.47*(inside+shell);
        let clock = g.sky_time.y*1.5 + 11.2*seed.y;
        let y = body.y;
        let sway = 0.127*y*sin(17.3*y-clock)+0.028*sin(8.21*y-0.72*clock);
        let strand = (body.x+sway)*24.0 + 0.23*sin(22.0*y+clock+21.0*body.x);
        let end = 0.31+0.11*cos(floor(strand+0.5)*1.83+seed.x*4.0);
        let mask = (1.0-smoothstep(2.3,3.4,abs(strand))) * smoothstep(0.0,0.022,y);
        let tips = mask * (1.0-smoothstep(0.57*end,end,y));
        let thread = sky_ridge(fract(strand+0.5)-0.5, max(0.065,px*s*19.0));
        let trail = thread*tips*(0.38+0.22*sin(y*62.0-clock));
        let tint = sky_ink(seed.z);
        light += sky_fill(seed.x)*select(0.48,1.0,near) * (0.064+tint)*(gain.x*membrane+gain.y*trail);
    }
    let spores = p + 1.79*cam + vec2f(0.021,0.061)*g.sky_time.z;
    return light + 1.52*sky_particles(spores, px+0.0017, 0.61);
}

fn sky_rain(p: vec2f, cam: vec2f, px: f32) -> vec3f {
    let gain = sky_gain();
    var light = vec3f(0.0);
    for (var i=0; i<2; i++) {
        let near = i==1;
        let q = (p+cam*select(0.34,1.44,near))*select(28.0,14.0,near);
        let column = sky_seed(vec2f(q.x,19.17));
        let rate = 0.13+0.26*column.y;
        let row = floor(q.y*0.71);
        let local = fract(vec2f(q.x,q.y*0.71));
        let phase = fract(column.z+g.sky_time.x*rate-row*0.039);
        let cell = floor(local*vec2f(6.0,8.0));
        let seed = sky_seed(vec2f(q.x,row+floor(g.sky_time.x*1.12))) * 563.0;
        let glyph = sky_seed(cell+floor(seed.xy)).x;
        let inset = step(cell.x,4.0)*step(cell.y,6.0);
        let ink = step(0.57,glyph)*inset*exp(-phase*4.7);
        let t = fract(column.z+g.sky_time.y*rate-q.y*0.02769);
        let streak = sky_ridge(local.x-0.39,0.12)*exp(-t*19.0);
        let head = sky_ridge(t-0.024,0.014)*(1.0-abs(local.x-0.39));
        let dye = sky_ink(0.31*column.z+0.62*f32(i));
        let trail = 0.38*streak + 0.53*head;
        light += sky_fill(column.x)*select(0.57,1.0,near) * (gain.x*dye*ink*0.56+gain.y*(0.18+dye)*trail);
    }
    let bits = sky_gravity(p + cam*1.91)*vec2f(18.0,14.0)-vec2f(0.0,g.sky_time.z*4.3);
    let byte = sky_seed(bits);
    let d = abs(fract(bits)-0.5);
    let pulse = smoothstep(0.91,1.0,byte.z)*(1.0-smoothstep(0.049,0.091+px*12.0,max(d.x,d.y*0.6)));
    return light + gain.z*(0.24+sky_ink(byte.y))*pulse;
}

// Preserve the original skies' layout and palette at the default settings.
// Their stars now respond to a separate signal from the primary artwork.
fn sky_classic(mode: i32, p: vec2f, cam: vec2f, px: f32, around: f32) -> vec3f {
    let gain = sky_gain();
    let t = g.sky_time;
    let base = vec3f(0.014, 0.019, 0.045);
    if mode == 4 {
        let a = p + cam + vec2f(0.55*cos(t.x*0.11),0.37*sin(t.x*0.14));
        let b = p + cam - vec2f(0.55*cos(t.y*0.11),0.37*sin(t.y*0.14));
        let cool = sky_ink(0.07) * (0.14*exp(-2.65*dot(a,a)/g.sky.x));
        let warm = sky_ink(0.93) * (0.17*exp(-2.23*dot(b,b)/g.sky.x));
        return gain.x*cool + gain.y*warm + gain.z*base;
    }
    var sky = vec3f(0.0);
    if mode == 1 {
        sky = gain.x*base + g.sky_mix.x*around*sky_nebula(p+cam,t.x);
    } else if mode == 3 {
        sky = 0.5*(gain.x+gain.y)*base + sky_aurora(p,cam)*(0.28+0.72*around);
    }
    let near = sky_gravity(p+1.83*cam);
    let distant = p+0.45*cam;
    let weight = vec3f(0.73,0.84,1.0)*(0.38+0.62*around);
    if mode == 2 {
        let front = dust(near*19.0,t.y,px*22.0);
        let back = dust(distant*39.0,t.x,px*32.0);
        let grains = dust(sky_gravity(distant)*74.0,t.z,px*46.0);
        return base*gain.x + weight*2.05*(gain.y*front+gain.x*0.58*back+gain.z*0.31*grains);
    }
    let clock = select(t.y,t.z,mode==3);
    let stars = dust(near*19.0,clock,px*22.0)+0.58*dust(distant*39.0,clock,px*32.0);
    let grains = dust(sky_gravity(distant)*74.0,t.z,px*46.0);
    return sky + weight*0.88*(select(gain.y,gain.z,mode==3)*stars + gain.z*0.31*grains);
}

// Composite in display space after foreground highlight rolloff. Keep the
// central region clear even when an effect is zoomed in or has a strong mix.
fn backdrop(xy: vec2f, px: f32) -> vec3f {
    let mode = i32(g.lens.z);
    if mode == 0 || g.lens.y <= 0.0 || g.sky.x <= 0.0 || all(g.sky_mix.xyz <= vec3f(0.0)) {
        return vec3f(0.0);
    }
    let t = g.screen.w;
    let depth = g.sky.y;
    let cam = depth*(0.076*sin(g.eye.xy) + vec2f(0.048*sin(t*0.06),0.062*cos(t*0.035)));
    let around = smoothstep(0.33,0.89,length(xy));
    let frequency = 1.0/max(0.2,g.sky.z);
    let p = rotate2(xy, g.sky.w)*frequency;
    let w = px*frequency;
    let exposure = g.lens.y*min(1.0, g.sky.x);
    if mode < 5 {
        return exposure*sky_classic(mode,p,cam,w,around);
    }
    var sky = vec3f(0.0);
    switch mode {
        case 5: { sky = sky_lotus(p,cam,w); }
        case 6: { sky = sky_cosmos(p,cam,w); }
        case 7: { sky = sky_neural(p,cam,w); }
        case 8: { sky = sky_cathedral(p,cam,w); }
        case 9: { sky = sky_horizon(p,cam,w); }
        case 10: { sky = sky_tide(p,cam,w); }
        case 11: { sky = sky_rain(p,cam,w); }
        // Echo copies are composed from real frame history in the post pass.
        case 12: { sky = sky_particles(p+cam,w,1.0)*0.66; }
        default: { return vec3f(0.0); }
    }
    // Preserve luminous pinpoints, tame peaks where several layers overlap.
    let shade = 0.044 + 0.956*around;
    return exposure*shade*sky / (1.0 + 0.53*sky);
}
