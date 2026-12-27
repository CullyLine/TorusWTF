// A unit-height spectral line and two differently sized diffusion lobes.
fn pg_line(d: f32, width: f32) -> f32 {
    let q = d / width;
    return 1.0 / (1.0 + q * q);
}

fn pg_view(yaw: f32, pitch: f32) -> mat3x3f {
    let a = sin(yaw);
    let b = cos(yaw);
    let c = sin(pitch);
    let d = cos(pitch);
    return mat3x3f(vec3f(b, -a*c, a*d), vec3f(0.0, d, c), vec3f(-a, -b*c, b*d));
}

fn pg_arc(offset: f32, w: f32, tint: vec3f, glow: f32) -> vec3f {
    let core = pg_line(offset, w);
    let plume = 0.23 * pg_line(offset, 4.0*w) + 0.047 * pg_line(offset, 16.0*w);
    return (0.52*tint + vec3f(0.48)) * core * core + tint * plume * glow;
}

fn plasma(p: vec2f, px: f32, t: f32) -> vec3f {
    let radius = 0.81 + 0.013*g.beat.w;
    let q = p / radius;
    let r = length(q);
    let glow = 0.45 + 1.25*g.tuning.z;
    let glass = palette(0.52);
    let hot = vec3f(1.0, 0.31, 0.076);
    let edge = r - 1.0;
    let aa = max(px/radius, 0.0008);
    let angle = q / max(r, 0.001);
    let rimKey = pow(max(0.0, dot(angle, vec2f(-0.58, -0.814))), 10.0);
    let rimFill = pow(max(0.0, dot(angle, vec2f(0.82, 0.572))), 18.0);
    let strip = 0.11 + 0.60*rimKey + 0.38*rimFill;
    var color = (glass + vec3f(0.12)) * strip *
        (pg_line(edge, max(0.002, aa)) + glow * 0.055 * pg_line(edge, 0.05));
    if r > 1.0 + aa { return color; }

    let front = sqrt(max(0.0, 1.0 - r*r));
    let n = vec3f(q, front);
    let inside = 1.0 - smoothstep(1.0 - aa, 1.0 + aa, r);
    let fresnel = pow(1.0 - front, 2.6);
    let spec = max(0.0, dot(n, normalize(vec3f(-0.55, -0.68, 0.51))));
    let reflected = reflect(vec3f(0.0,0.0,-1.0), n);
    let ribbon = pg_line(reflected.x + 0.34, 0.036) * smoothstep(0.38, 0.83, -reflected.y);
    color += (0.4*glass + vec3f(0.54)) * inside *
        (0.15*pow(spec, 65.0) + 0.24*pow(spec, 460.0) + ribbon*0.067);
    color += glass * inside * (0.013 + fresnel*0.23 + pg_line(edge + 0.019, 0.003)*strip*0.42);

    // Current channels terminate on a rotating Fibonacci sphere. The two
    // depth hemispheres have different focus and intensity through the glass.
    let clock = t*0.39 + g.travel.z*0.24 + g.travel.x*0.17;
    let view = pg_view(g.eye.x + clock*0.47, g.eye.y + 0.24*sin(clock*0.55));
    let bend = 0.55 + 0.64*g.tuning.y + 0.31*g.audio.y + 0.16*g.beat.x;
    let agitation = t*1.36 + g.travel.y*0.29 + g.travel.w*0.75;
    let coreR = 0.088 + 0.032*g.audio.x + 0.018*g.audio.w;
    let coreD = r - coreR;
    let phase = g.travel.x * 1.32;
    var charge = vec3f(0.0);
    if r > coreR - aa {
        for (var i = 0; i < 16; i++) {
            let k = f32(i);
            let seed = k * 7.6713 + 2.56;
            let y = (k - 7.5) * 0.121;
            let theta = k*2.399963 + 0.31*sin(seed + clock) + 0.21*sin(phase+seed);
            let ring = sqrt(1.0 - y*y);
            let end = view * vec3f(cos(theta)*ring, y, sin(theta)*ring);
            let reach = max(length(end.xy), 0.013);
            let axis = end.xy / reach;
            let f = dot(q, axis) / reach;
            let side = dot(q, vec2f(-axis.y, axis.x));
            if f < 0.0 || f > 1.35 || abs(side) > 0.48 { continue; }
            let u = min(f, 1.0);
            let taper = 4.0*u*(1.0-u);
            let walk = u*3.14 + seed + 0.86*agitation;
            // Incommensurate triangular harmonics yield sharp, continuously
            // drifting elbows. Their envelope pins both ends of each strike.
            let saw = abs(fract(u*vec4f(3.3,8.8,18.2,47.5) +
                seed*vec4f(0.17,0.42,0.72,0.83) +
                agitation*vec4f(0.14,-0.26,0.52,-0.71)) - vec4f(0.5)) - vec4f(0.25);
            let noise = dot(saw, vec4f(0.13,0.067,0.048,0.019));
            let offset = side - (0.084*sin(walk) + noise)*taper*bend;
            let fork = smoothstep(0.44, 0.98, u);
            let split = select(-1.0,1.0,(i & 1)==0) * fork * (0.115 + 0.06*g.beat.x);
            let path = offset - split - fork*noise;
            let life = 0.5 + 0.5*sin(seed + clock*1.75 + 0.7*phase);
            let flash = life*life + g.audio.w*0.49 + g.mood.y*0.23;
            let strength = (0.30 + flash*0.78) * (0.74 + 0.27*end.z);
            let w = max(aa*0.65, (0.0043-0.0026*u)*(1.0+0.35*g.audio.z));
            let tint = palette(0.5 + 0.47*sin(1.92*u + 1.65*k + 0.29*clock));
            let tail = 1.0 - smoothstep(0.99,1.009,f);
            charge += pg_arc(offset,w,tint,glow) * (strength*tail);
            charge += pg_arc(path,w*0.59,mix(tint,glass,0.5),glow) *
                (strength*tail*fork*(0.48+0.3*g.beat.x));

            // Hat-driven runners travel outwards and discharge into glass.
            let rider = fract(agitation*0.39 + k*0.61803 + 0.16*g.travel.x);
            let spike = pg_line((f - rider)*reach, 0.017) * pg_line(offset, 0.01);
            let spot = distance(q, end.xy);
            let contact = pg_line(spot,0.018) + glow*0.16*pg_line(spot,0.058);
            charge += (tint + vec3f(0.18)) * strength *
                (0.6*contact + spike*(0.36+g.beat.y*1.16)*g.detail.x);
        }
    }
    color += charge * inside * smoothstep(-aa, 0.027, coreD) * (1.0 - 0.48*fresnel);
    // Incandescent electrode beneath a translucent amber corona.
    let z = sqrt(max(0.0, 1.0 - r*r/(coreR*coreR)));
    let ember = 0.45 + 0.55*pow(max(0.0, dot(vec3f(q/coreR,z), vec3f(-0.38,-0.57,0.72))), 4.0);
    let halo = pg_line(coreD,0.023)*0.31 + pg_line(coreD,0.14)*0.138;
    color += hot * glow * halo * (1.0 + 0.53*g.audio.x) * inside;
    let electrode = mix(hot,vec3f(1.0,0.88,0.58),z*z*ember) * (0.54+0.32*ember);
    color = mix(color, electrode, 1.0-smoothstep(-aa,aa,coreD));
    return color + vec3f(0.52,0.22,0.088)*pg_line(coreD,0.003);
}

fn flight_turn(s: f32, t: f32) -> f32 {
    return (0.063*s + 0.29*sin(s*0.41+0.19*t))*(0.2+1.4*g.tuning.y) +
        0.11*g.travel.y + 0.08*sin(t*0.39);
}

// Evaluate cylinder-wall fragments in world coordinates, then project the
// ray onto the nearby planes of the independent octagonal gate assemblies.
fn tunnel(p: vec2f, px: f32, t: f32) -> vec3f {
    let glow = 0.45 + 1.2*g.tuning.z;
    let fly = t*1.46 + g.travel.x*0.31 + g.travel.z*1.24 + g.eye.w*0.35;
    let spacing = 1.55;
    let gaze = vec2f(0.12*sin(g.eye.x), 0.092*sin(g.eye.y));
    let vanishing = gaze + vec2f(0.085*cos(fly*0.115), 0.062*sin(fly*0.182));
    let ray = p - vanishing / (1.0 + 0.51*dot(p,p));
    let radial = max(length(ray), 0.0005);
    let angle = atan2(ray.y, ray.x + 0.00001);
    let aperture = 1.93 + 0.085*g.audio.x + 0.12*g.audio.w;
    let z = min(90.0,aperture*1.24/radial);
    let zWorld = z + fly;
    let az = angle - flight_turn(zWorld,t);
    let sector = az*1.273239545;
    let panel = fract(sector+0.5)-0.5;
    let u = abs(panel)*2.0;
    let v = abs(fract(zWorld/spacing+0.5)-0.5)*2.0;
    let haze = exp(-z*0.078);
    let aa = clamp(px*z*0.86,0.0003,0.18);
    let hue = 0.50 + 0.46*sin(az*2.0 + 0.195*zWorld + t*0.16);
    let steel = palette(hue);
    let trim = palette(1.0-hue);
    let bevel = max(max(u-0.868,v-0.87),u+v-1.54);
    let flank = 0.4+0.6*abs(sin(az*8.0));
    let panelLight = 0.60 + 0.40*sin(0.38*zWorld+3.0*az);
    var wall = (steel+vec3f(0.024)) * flank *
        (0.009 + 0.036*panelLight*(1.0-smoothstep(-0.09,0.03,bevel)));
    wall += trim * (pg_line(bevel,max(0.013,aa))*0.077 +
                    pg_line(bevel+0.104,max(0.007,aa))*0.025);
    // Axial strips carry a traveling snare pulse through the rib bays.
    let chase = pow(0.5 + 0.5*cos(0.83*zWorld - 1.66*t - g.travel.y*1.2), 6.0);
    let cable = pg_line(u-0.955,max(0.014,aa)) + glow*0.13*pg_line(u-0.955,0.113);
    let led = pg_line(u-0.53,max(0.016,aa)) * (1.0-smoothstep(0.41,0.46,v));
    wall += (trim+vec3f(0.08))*cable*(0.165 + 0.28*chase + 0.16*g.beat.x);
    wall += (steel+vec3f(0.18))*led*(0.19 + 0.15*g.mood.w);
    let mist = palette(0.5+0.35*sin(t*0.13));
    var color = wall*haze*(1.0-smoothstep(10.0,30.0,z));
    color += mist * (1.0-haze) * (0.048 + 0.028*g.mood.x) * exp(-0.6*radial);

    // Resolve a finite range of depths around the analytical intersection,
    // drawing back to front. The optical depth of each gate mutes distant
    // reflections. The geometry recesses become wider as the viewer approaches.
    let plane = floor((aperture/radial+fly)/spacing + 0.5);
    for (var i=2; i>=-2; i--) {
        let id = plane + f32(i);
        let world = id*spacing;
        let depth = world-fly;
        if depth <= 0.1 || depth >= 30.0 { continue; }
        let phase = angle - flight_turn(world,t);
        let cell = phase*1.273239545;
        let folded = (fract(cell+0.5)-0.5)*0.785398163;
        let across = abs(sin(folded))*depth*radial;
        let axial = cos(folded)*depth*radial;
        let side = floor(cell+0.5);
        let idx = fract(side*0.375+id*0.61803399);
        let notch = smoothstep(0.43,0.47,across) - smoothstep(0.535,0.562,across);
        let rib = axial - aperture + 0.058*notch +
            0.042*g.beat.x*sin(world*0.71+1.72*t);
        let footprint = max(0.0014,px*depth*0.73);
        let fog = exp(-depth*0.081)*(1.0-smoothstep(13.5,30.0,depth));
        let bandColor = palette(0.5 + 0.47*cos(0.52*world+side*1.5707963+0.23*t));
        let inside = smoothstep(-0.064-footprint,-0.064+footprint,rib) *
                     (1.0-smoothstep(0.115-footprint,0.115+footprint,rib));
        let bevelLight = pg_line(rib+0.036,0.012) + pg_line(rib-0.096,0.006);
        let cap = smoothstep(0.60,0.67,across);
        let facet = 0.027+0.07*cap+0.11*bevelLight+0.072*notch;
        let metal = (bandColor+vec3f(0.035))*facet;
        color = mix(color,metal*fog,inside*min(1.0,fog*3.0));
        let spark = pow(0.5+0.5*cos(t*2.3+world*0.53+side*1.5707963),4.0);
        let power = 0.20 + 0.19*spark + 0.14*g.audio.z + 0.21*g.mood.y;
        let edge = pg_line(rib+0.056,max(0.006,footprint));
        let piping = pg_line(rib-0.031,max(0.011,footprint)) *
            (1.0-smoothstep(0.28,0.30,across));
        let trimLight = (bandColor+vec3f(0.13)) * edge * power +
            (trim*0.74+vec3f(0.16))*piping*(0.53+0.21*g.beat.y);
        let spill = pg_line(rib+0.05,0.044)*0.064 + pg_line(rib+0.05,0.18)*0.018;
        let jewel = pg_line(across-0.665,0.021)*pg_line(rib-0.013,0.03);
        color += (trimLight + bandColor*glow*spill + (bandColor+vec3f(0.38))*jewel*
                  (0.27 + 0.6*idx + 0.3*g.beat.y)) * fog;
    }
    // A second population travels inside the aperture. Perspective stretches
    // each tracer into a streak as its distance from the lens diminishes.
    let lane = (angle+3.14159265)*15.2788745;
    let laneId = floor(lane);
    let seed = fract(laneId*0.61803399 + 0.27);
    let traceZ = (0.35+seed*1.38)/radial;
    let along = abs(fract((traceZ+fly)*0.25+seed*4.1)-0.5);
    let width = max(px*12.0/radial,0.018);
    let trace = pg_line(fract(lane)-0.5,width)*pg_line(along,0.013+0.017*g.beat.z);
    color += (palette(seed)+vec3f(0.15))*trace*g.detail.x*(0.27+g.beat.y*0.32)*
        smoothstep(0.12,0.46,radial);
    return color*(0.71+0.29*smoothstep(0.07,0.46,radial)) /
        (1.0 + 0.19*radial*radial);
}

// Each particle contributes the square of its visible half-thickness along
// the view ray. Carry the weighted circle center through the smooth maximum:
// p - center is then the in-plane component of the analytic surface normal.
fn choir_section(p: vec2f, node: vec4f, view: mat3x3f, center: vec3f, warp: f32) -> vec4f {
    let height = (node.y - center.y) / max(node.w,0.001);
    let angle = warp * height;
    let cs = cos(angle);
    let sn = sin(angle);
    let local = node.xyz-center;
    let point = view * (center + vec3f(local.x*cs - local.z*sn,
        local.y, local.x*sn + local.z*cs));
    let scale = 3.7 / (3.7 - point.z);
    let screen = point.xy*scale;
    let r = node.w*scale;
    let d = p - screen;
    return vec4f(screen,point.z,r*r-dot(d,d));
}

fn choir_join(a: vec4f, b: vec4f, k: f32) -> vec4f {
    let h = clamp(0.5 + (a.w-b.w)*0.5/k, 0.0, 1.0);
    let join = mix(b,a,h);
    return vec4f(join.xyz,join.w + k*h*(1.0-h));
}

fn choir_veil(n: vec3f, h: vec2f, group: f32, t: f32, lift: f32) -> vec3f {
    let sun = normalize(vec3f(-0.61,-0.88,0.93));
    let reflected = reflect(vec3f(0.0,0.0,-1.0),n);
    let lambert = max(0.0,dot(n,sun));
    let fresnel = pow(max(0.0,1.0-n.z),2.9);
    let v = sin(2.4*h.x + 1.68*h.y + 0.52*t + group) +
        0.71*sin(3.7*h.y + 2.5*n.z - 0.47*t + g.travel.w*0.44);
    let m = 1.6*n.y + n.x*0.67 + 0.8*v + 0.26*sin(4.1*h.x+0.41*t);
    let hue = 0.50 + 0.48*sin(0.73*m + group*2.06 + 0.84);
    let body = palette(hue);
    let rim = palette(1.0-hue);
    let radiance = 0.5 + 0.5*sin(m*3.62+v+0.71*t);
    let caustic = pow(radiance,12.0)*smoothstep(0.28,0.81,abs(n.y+0.51*n.x));
    let ribbon = pow(0.5+0.5*sin(13.0*m+v*1.4+1.77*t),18.0) * caustic;
    let scattering = max(0.0,-dot(n,sun));
    let lit = 0.166 + 0.31*lambert + 0.061*lift;
    var skin = body*lit + rim*(0.045 + 0.11*scattering*scattering);
    skin += mix(rim,body,0.31) * (0.072*caustic + 0.12*ribbon +
        (0.22+0.34*g.tuning.z)*fresnel);

    // Clearcoat. Curved reflections of a softbox, a white overhead strip
    // and a narrow colored light sweep around the deformed normals.
    let key = max(0.0,dot(reflected,sun));
    let stripe = pg_line(reflected.y + 0.73 - 0.16*reflected.x,0.038) *
        smoothstep(-0.67,0.12,reflected.z);
    let back = max(0.0,dot(reflected,normalize(vec3f(0.82,0.14,-0.55))));
    let gleam = 0.14*pow(key,12.0) + 0.57*pow(key,94.0) + 0.29*stripe;
    let pearl = mix(rim,vec3f(1.0),0.73);
    skin += pearl*gleam*(0.71+0.25*g.beat.y);
    skin += (rim+vec3f(0.12))*pow(back,22.0)*(0.35+0.26*g.audio.z);
    return skin;
}

fn lava(p: vec2f, px: f32, t: f32) -> vec3f {
    if dot(p,p) > 1.7 { return vec3f(0.0); }
    let view = pg_view(0.46*sin(g.eye.x) + 0.13*sin(t*0.26), 0.43*sin(g.eye.y));
    let warp = 0.12 + g.tuning.y*0.71 + 0.19*g.mood.z;
    let glow = 0.46 + g.tuning.z;
    let activity = vec4f(g.audio.x,g.audio.y,g.audio.z,g.beat.w);
    let strike = vec4f(g.audio.w,g.beat.x,g.beat.y,g.beat.z);
    var color = vec3f(0.0);
    var depth = -4.0;
    var mist = vec3f(0.0);
    for (var i=0; i<4; i++) {
        let k = f32(i);
        let base = i*4;
        let a = g.bodies[base];
        let b = g.bodies[base+1];
        let c = g.bodies[base+2];
        let d = g.bodies[base+3];
        let center = (a.xyz+b.xyz+c.xyz+d.xyz)*0.25;
        let focal = view*center;
        let screen = focal.xy*(3.7/(3.7-focal.z));
        let r = max(0.01,a.w);
        let q = (p-screen)/r;
        let rr = dot(q,q);
        if rr > 10.0 { continue; }
        let tint = palette(0.5+0.5*sin(k*2.06+0.84));
        let lift = activity[i] + 0.32*strike[i];
        mist += tint*glow*(0.085+0.031*lift)*exp(-0.94*rr);
        let softness = r*r*(0.67+0.20*g.mood.z+0.084*g.mood.y);
        let first = choir_join(choir_section(p,a,view,center,warp),
                               choir_section(p,b,view,center,warp),softness);
        let second = choir_join(choir_section(p,c,view,center,warp),
                                choir_section(p,d,view,center,warp),softness);
        let section = choir_join(first,second,softness);
        let dz = sqrt(max(0.0,section.w));
        let surface = dz + section.z;
        let edge = max(0.000001,2.1*px*r);
        if section.w > -edge && surface > depth {
            let n = normalize(vec3f(p-section.xy,max(0.0001,dz)));
            let coverage = smoothstep(-edge,edge,section.w);
            let time = 0.72*t + g.travel.w*0.31 + 0.12*g.travel.x;
            let skin = choir_veil(n,q,k,time,lift);
            color = mix(color,skin,coverage);
            depth = surface;
        }
        // Pearls orbit with their parent mass. Local depth determines
        // whether a pearl passes in front of the skin or vanishes behind it.
        for (var j=0; j<10; j++) {
            let index = f32(j);
            if index*0.2 >= g.detail.x { break; }
            let seed = fract(k*0.387 + index*0.618 + 0.373);
            let phase = (0.38+seed*0.78)*t + g.travel.y*0.37 + k*1.77 + index*2.399;
            let dist = 1.48 + seed*0.42 + 0.19*strike[i];
            let orbit = vec3f(cos(phase),sin(phase),sin(2.0*phase+k)*0.63) * dist;
            let diff = q - orbit.xy;
            let rPearl = (0.046 + 0.135*seed*seed) * (0.9 + 0.39*g.beat.y);
            let dd = dot(diff,diff);
            if dd > 4.0*rPearl*rPearl { continue; }
            let z = sqrt(max(0.0,rPearl*rPearl-dd));
            let pearlDepth = focal.z + r*(orbit.z+z);
            if pearlDepth > depth {
                let normal = normalize(vec3f(diff,z+0.00001));
                let highlight = max(0.0,dot(normal,vec3f(-0.49,-0.58,0.65)));
                let pearl = (tint+vec3f(0.04))*(0.19+0.28*(1.0-normal.z))
                    + vec3f(0.71)*pow(highlight,11.0);
                let w = max(px/r,0.001);
                let alpha = 1.0-smoothstep(rPearl-w,rPearl+w,sqrt(dd));
                color = mix(color,pearl,alpha*smoothstep(index*0.2,index*0.2+0.15,g.detail.x));
            }
        }
    }
    return color + mist;
}
