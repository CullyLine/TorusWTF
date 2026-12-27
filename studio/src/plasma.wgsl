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

// Burst effects make a single pass. Continuous and Reveal can also sustain
// them, using the layer's integrated clock instead of repeating a trigger.
fn pg_pass(layer: vec4f, speed: f32) -> f32 {
    return select(fract(layer.w * speed), layer.z, layer.z > 0.0);
}

// Three different populations share a rotating scaffold of contact points.
// Only the camera and free-running time are common. In particular the charge
// carriers still have a path to run along when the main arcs are muted.
fn pg_discharge(q: vec2f, r: f32, aa: f32, t: f32, glow: f32) -> vec3f {
    let arcs = g.layers[1];
    let forks = g.layers[2];
    let particles = g.layers[3];
    let current = particles.x * (g.detail.x + 1.5*g.accents.z);
    if arcs.x + forks.x + current <= 0.0 || r < 0.06 { return vec3f(0.0); }
    let view = pg_view(g.eye.x + t*0.23, g.eye.y + 0.24*sin(t*0.22));
    let bend = 0.55 + 0.64*g.tuning.y;
    let leader = pg_pass(forks, 1.27);
    let cloud = pg_pass(particles, 1.05);
    var charge = vec3f(0.0);
    for (var i = 0; i < 16; i++) {
        let k = f32(i);
        let seed = k * 7.6713 + 2.56;
        let y = (k - 7.5) * 0.121;
        let theta = k*2.399963 + 0.31*sin(seed + t*0.39);
        let ring = sqrt(1.0 - y*y);
        let end = view * vec3f(cos(theta)*ring, y, sin(theta)*ring);
        let reach = max(length(end.xy), 0.013);
        let axis = end.xy / reach;
        let f = dot(q, axis) / reach;
        let side = dot(q, vec2f(-axis.y, axis.x));
        if f < 0.0 || f > 1.35 || abs(side) > 0.48 { continue; }
        let u = min(f, 1.0);
        let taper = 4.0*u*(1.0-u);
        // Drifting triangular harmonics make sharp elbows without letting
        // either endpoint drift off the electrode or the glass.
        let saw = abs(fract(u*vec4f(3.3,8.8,18.2,47.5) +
            seed*vec4f(0.17,0.42,0.72,0.83) +
            t*vec4f(0.21,-0.39,0.78,-1.065)) - vec4f(0.5)) - vec4f(0.25);
        let noise = dot(saw, vec4f(0.13,0.067,0.048,0.019));
        let offset = side - (0.084*sin(u*3.14+seed+t*1.20) + noise)*taper*bend;
        let w = max(aa*0.65, 0.0043-0.0026*u);
        let tint = palette(0.5 + 0.47*sin(1.92*u + 1.65*k + 0.13*t));
        let focus = (0.72 + 0.28*end.z) * (1.0-smoothstep(0.99,1.009,f)) *
            (1.0-smoothstep(0.39,0.48,abs(side))) * smoothstep(0.0,0.04,f);

        if arcs.x > 0.0 {
            let life = 0.5 + 0.5*sin(seed + arcs.w*1.83 - u*3.4);
            let strength = (0.30 + life*life*0.89 + arcs.y*0.32) * arcs.x;
            let silk = offset - arcs.y*taper*0.025*sin(6.0*u+seed-arcs.w*2.3);
            let spot = distance(q, end.xy);
            let contact = pg_line(spot,0.018) + glow*0.16*pg_line(spot,0.058);
            charge += (pg_arc(silk,w*(1.0+0.34*arcs.y),tint,glow)*focus +
                       (tint+vec3f(0.18))*contact*0.57) * strength;
        }
        if forks.x > 0.0 {
            let branch = smoothstep(0.22, 0.90, u);
            let split = select(-1.0,1.0,(i & 1)==0) * branch * (0.131 + 0.07*forks.y);
            let jagged = noise + 0.035*sin(47.0*u - forks.w*22.0 + seed);
            let path = offset - split - branch*jagged;
            let spark = pg_line(u-0.22-leader*1.18,0.13);
            let flame = mix(tint,vec3f(0.98,0.41,0.092),0.56);
            let fork = pg_arc(path, w*0.86, flame, glow)
                + pg_arc(path+split*0.53+branch*noise*1.8, w*0.63, tint, glow)*branch*0.66;
            charge += fork * (focus*forks.x*(0.14+branch)*(0.53+1.32*spark));
        }
        if current > 0.0 {
            let rider = fract(cloud*1.17 + k*0.61803 + 0.63*g.accents.w);
            let along = (f - rider)*reach;
            let width = max(aa, 0.009 + 0.004*particles.y);
            let bead = pg_line(along,width*1.52)*pg_line(offset,width);
            let tail = pg_line(along+0.034,0.062)*pg_line(offset,width*0.55);
            let flare = pg_line(along,0.046)*pg_line(offset,0.039);
            charge += (tint+vec3f(0.31)) * (bead + 0.36*tail + 0.085*glow*flare) *
                      (current*focus*(1.1+0.48*particles.y));
        }
    }
    return charge * smoothstep(0.062,0.105,r);
}

// Sweeping tilted orbits. Each wire changes focus between the near and far
// sides of the globe and carries a traveling, spectrally split highlight.
fn pg_loops(q: vec2f, aa: f32, glow: f32, layer: vec4f) -> vec3f {
    var light = vec3f(0.0);
    for (var i=0; i<3; i++) {
        let id = f32(i);
        let a = 1.0472*id + 0.39*layer.w + g.eye.x;
        let tilt = 0.44 + 0.21*sin(0.79*layer.w+2.09*id+g.eye.y);
        let xy = rotate2(q,a)/vec2f(1.0,tilt);
        let radius = 0.56 + 0.12*id + 0.083*layer.y;
        let d = (length(xy)-radius) * mix(1.0,tilt,min(1.0,abs(xy.y)/radius));
        let phase = 2.6*layer.w + 2.09*id;
        let flare = pg_line(length(xy - radius*vec2f(cos(phase),sin(phase))),0.04);
        let tint = palette(0.5+0.48*sin(id*2.08+xy.y*1.6+layer.w*0.47));
        let focus = 0.47+0.33*xy.y;
        light += pg_arc(d,max(aa*0.72,0.002),tint,glow)*(focus*0.65 + flare)
            + (tint+vec3f(0.08))*(pg_line(d+0.021,aa)*0.20*focus + 0.63*flare);
    }
    return light * layer.x;
}

// Pairs of arcing prominences spring from the limb of the sphere.
fn pg_prominences(r: f32, angle: f32, aa: f32, glow: f32, layer: vec4f) -> vec3f {
    let phase = pg_pass(layer,0.35);
    let sector = fract((angle + layer.w*0.12)*0.159154943)*11.0;
    let x = fract(sector)-0.5;
    let seed = fract(floor(sector)*0.61803);
    let height = (0.22+0.43*seed) * (0.24+0.83*sin(phase*3.14159)+0.08*layer.y);
    let h = (r-0.91)/height;
    let foot = x + 0.095*sin(3.45*h+seed*6.28+layer.w*1.97)*h;
    let d = (length(vec2f(foot*2.85,h))-1.0)*min(height,0.22);
    let noise = sin(h*21.0+layer.w*5.4+seed*17.0)*0.006;
    let tint = mix(palette(seed),vec3f(1.0,0.24,0.061),0.46);
    let roots = smoothstep(0.88,1.035,r);
    let jet = pg_arc(d+noise,max(aa,0.003),tint,glow) * 0.57;
    let strands = pg_line(d+0.027-noise,0.006) + 0.31*pg_line(d+0.012,0.028);
    let taper = 1.0-smoothstep(0.41,0.5,abs(x));
    return (jet + tint*strands*0.33) * (taper*layer.x*roots*(1.0-smoothstep(1.02,1.45,h)));
}

fn plasma(p: vec2f, px: f32, t: f32) -> vec3f {
    let q = p / 0.81;
    let r = length(q);
    let glow = 0.45 + 1.25*g.tuning.z;
    let aa = max(px/0.81, 0.0008);
    let angle = atan2(q.y,q.x + 0.00001);
    let sphere = g.layers[0];
    let loops = g.layers[4];
    let wave = g.layers[5];
    let veil = g.layers[6];
    let flares = g.layers[7];
    var color = vec3f(0.0);
    if flares.x > 0.0 && r > 0.88 && r < 1.77 {
        color += pg_prominences(r,angle,aa,glow,flares);
    }
    if wave.x > 0.0 {
        let phase = pg_pass(wave,0.73);
        let d = r-0.095-1.48*phase - 0.024*wave.y*sin(angle*5.0+wave.w*2.0);
        let tint = palette(0.5+0.44*cos(2.0*angle+wave.w));
        let ripples = pg_line(d+0.072,0.011) + 0.46*pg_line(d+0.12,0.007);
        color += (pg_arc(d,max(aa,0.004),tint,glow)*0.51 + tint*ripples*0.29) * wave.x;
    }

    let edge = r - 1.0;
    let front = sqrt(max(0.0, 1.0 - r*r));
    let n = vec3f(q, front);
    let inside = 1.0 - smoothstep(1.0 - aa, 1.0 + aa, r);
    let fresnel = pow(1.0 - front, 2.6);
    if r < 1.0+aa {
        color += pg_discharge(q,r,aa,t,glow) * inside * (1.0 - 0.48*fresnel);
        if loops.x > 0.0 { color += pg_loops(q,aa,glow,loops) * inside; }
        if veil.x > 0.0 {
            // Two draped curtains on the inside of the globe. Fine vertical
            // rays vary in length so the edge shimmers as it turns.
            let pole = pg_view(0.37*veil.w+g.eye.x, 0.46*sin(veil.w*0.63)+g.eye.y) * n;
            let u = atan2(pole.x,pole.z+0.00001);
            let latitude = pole.y + 0.19*sin(3.0*u+veil.w) + 0.12*sin(8.0*u-veil.w);
            let h = abs(latitude)-0.24-0.09*veil.y;
            let rays = 0.50 + 0.31*sin(91.0*u+8.0*veil.w) + 0.19*sin(47.0*u-veil.w*3.0);
            let silk = pg_line(h,0.024) + rays*pg_line(h-0.043,0.07+0.127*rays);
            let hue = 0.5+0.45*sin(2.0*u+latitude*2.1+veil.w*0.74);
            color += palette(hue) * (0.15*veil.x*inside*(1.0-0.83*fresnel)*silk);
        }
    }

    if sphere.x <= 0.0 { return color; }
    let glass = palette(0.52);
    let axis = q / max(r, 0.001);
    let rimKey = pow(max(0.0, dot(axis, vec2f(-0.58, -0.814))), 10.0);
    let rimFill = pow(max(0.0, dot(axis, vec2f(0.82, 0.572))), 18.0);
    let strip = 0.11 + 0.60*rimKey + 0.38*rimFill;
    color += (glass + vec3f(0.12)) * (sphere.x*strip) *
        (pg_line(edge, max(0.002, aa)) + glow * 0.055 * pg_line(edge, 0.05));
    if r > 1.0 + aa { return color; }
    let spec = max(0.0, dot(n, normalize(vec3f(-0.55, -0.68, 0.51))));
    let reflected = reflect(vec3f(0.0,0.0,-1.0), n);
    let ribbon = pg_line(reflected.x + 0.34, 0.036) * smoothstep(0.38, 0.83, -reflected.y);
    color += (0.4*glass + vec3f(0.54)) * (sphere.x*inside) *
        (0.15*pow(spec, 65.0) + 0.24*pow(spec, 460.0) + ribbon*0.067);
    color += glass * (sphere.x*inside) * (0.013 + fresnel*0.23 + pg_line(edge + 0.019, 0.003)*strip*0.42);

    // Incandescent electrode beneath a translucent amber corona.
    let hot = vec3f(1.0, 0.31, 0.076);
    let coreR = 0.106 + 0.065*sphere.y + 0.007*sin(sphere.w*1.6);
    let coreD = r - coreR;
    let z = sqrt(max(0.0, 1.0 - r*r/(coreR*coreR)));
    let ember = 0.45 + 0.55*pow(max(0.0, dot(vec3f(q/coreR,z), vec3f(-0.38,-0.57,0.72))), 4.0);
    let halo = pg_line(coreD,0.023)*0.31 + pg_line(coreD,0.14)*0.138;
    color += hot * glow * halo * (1.0 + 0.53*sphere.y) * (inside*sphere.x);
    let electrode = mix(hot,vec3f(1.0,0.88,0.58),z*z*ember) * (0.54+0.32*ember);
    let opacity = 1.0-smoothstep(-aa,aa,coreD);
    color *= 1.0-opacity*min(1.0,sphere.x);
    return color + sphere.x*(electrode*opacity + vec3f(0.52,0.22,0.088)*pg_line(coreD,0.003));
}

fn flight_turn(s: f32, t: f32) -> f32 {
    return (0.063*s + 0.29*sin(s*0.41+0.19*t))*(0.2+1.4*g.tuning.y) +
        0.08*sin(t*0.39);
}

// Backlit mechanical iris. The blades overlap in angular sectors, opening
// outwards as a single unit from the vanishing point towards the viewer.
fn pg_iris(r: f32, angle: f32, px: f32, layer: vec4f) -> vec3f {
    let phase = pg_pass(layer,0.32);
    let radius = 0.18 + 1.84*phase*phase + 0.074*layer.y;
    let h = (r - radius)/(0.29 + 0.51*radius);
    if h < -0.1 || h > 1.1 { return vec3f(0.0); }
    let sector = (angle - 0.21*layer.w + 1.1*phase + 0.43*h)*1.9098593;
    let idx = floor(sector);
    let u = fract(sector);
    let d = h - u*0.29;
    let aa = max(0.004, px / max(r,0.1));
    let edge = pg_line(d,aa*1.14) + 0.41*pg_line(d-0.061,aa);
    let cover = smoothstep(-aa,aa,d)*(1.0-smoothstep(0.62,1.0,h));
    let seam = pg_line(u-0.96,aa*1.9) + 0.39*pg_line(u-0.082,aa*1.4);
    let flute = pg_line(d-0.17,0.014)*(1.0-smoothstep(0.19,0.22,abs(u-0.49)));
    let hue = palette(0.5+0.49*cos(idx*1.0471976+layer.w*1.6));
    let blade = hue*(0.027+0.064*u*u+0.17*seam+0.39*flute);
    return (blade*cover + (hue+vec3f(0.13))*edge*0.72)*layer.x;
}

// Evaluate cylinder-wall fragments in world coordinates, then project the
// ray onto the nearby planes of the independent octagonal gate assemblies.
fn tunnel(p: vec2f, px: f32, t: f32) -> vec3f {
    let gates = g.layers[0];
    let panels = g.layers[1];
    let lights = g.layers[2];
    let particles = g.layers[3];
    let rails = g.layers[4];
    let boom = g.layers[5];
    let star = g.layers[6];
    let iris = g.layers[7];
    let glow = 0.45 + 1.2*g.tuning.z;
    let fly = t*1.68 + g.eye.w*0.35;
    let spacing = 1.55;
    let gaze = vec2f(0.12*sin(g.eye.x), 0.092*sin(g.eye.y));
    let vanishing = gaze + vec2f(0.085*cos(fly*0.115), 0.062*sin(fly*0.182));
    let ray = p - vanishing / (1.0 + 0.51*dot(p,p));
    let radial = max(length(ray), 0.0005);
    let angle = atan2(ray.y, ray.x + 0.00001);
    let aperture = 1.93 + 0.16*gates.y;
    let z = min(90.0,2.39/radial);
    let zWorld = z + fly;
    let az = angle - flight_turn(zWorld,t);
    let haze = exp(-z*0.078);
    let aa = clamp(px*z*0.86,0.0003,0.18);
    let hue = 0.50 + 0.46*sin(az*2.0 + 0.195*zWorld + t*0.16);
    let steel = palette(hue);
    let trim = palette(1.0-hue);
    var color = vec3f(0.0);
    if panels.x + lights.x > 0.0 && z < 30.0 {
        let panel = fract(az*1.273239545+0.5)-0.5;
        let u = abs(panel)*2.0;
        let v = abs(fract(zWorld/spacing+0.5)-0.5)*2.0;
        let bevel = max(max(u-0.868,v-0.87),u+v-1.54+0.13*panels.y);
        let flank = 0.4+0.6*abs(sin(az*8.0));
        let panelLight = 0.60 + 0.40*sin(0.38*zWorld+3.0*az-panels.w*0.69);
        var wall = (steel+vec3f(0.024)) * flank *
            (0.009 + (0.036+0.022*panels.y)*panelLight*(1.0-smoothstep(-0.09,0.03,bevel)));
        wall += trim * (pg_line(bevel,max(0.013,aa))*0.077 +
                        pg_line(bevel+0.104,max(0.007,aa))*0.025);
        wall *= panels.x;

        // An arriving train of pulses chases along the bevels of each bay.
        let phase = pg_pass(lights,0.81);
        let chase = pow(0.5 + 0.5*cos(0.93*z + phase*12.56637), 6.0);
        let cable = pg_line(u-0.955,max(0.014,aa)) + glow*0.13*pg_line(u-0.955,0.113);
        let led = pg_line(u-0.53,max(0.016,aa)) * (1.0-smoothstep(0.41,0.46,v));
        wall += (trim+vec3f(0.08))*cable*(0.20 + 0.69*chase + 0.11*lights.y)*lights.x;
        wall += (steel+vec3f(0.18))*led*(0.19 + 0.51*chase)*lights.x;
        color += wall*haze*(1.0-smoothstep(10.0,30.0,z));
    }
    if star.x > 0.0 {
        let mist = palette(0.5+0.41*sin(star.w*0.71));
        let v = rotate2(ray,0.32*star.w);
        let d = min(abs(v.x),abs(v.y));
        let streak = pg_line(d,max(0.003,px))*pg_line(radial,0.16+0.25*star.y);
        let disc = pg_line(radial,0.024+0.032*star.y);
        let fringe = pg_line(radial-0.115-0.09*star.y,0.005);
        color += star.x*(mist*(1.0-haze)*(0.12+0.18*star.y)*exp(-1.2*radial) +
            (mist+vec3f(0.3))*(streak*0.57+disc*1.26) + trim*fringe*0.15);
    }

    if gates.x > 0.0 {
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
                0.042*gates.y*sin(world*0.71+1.72*gates.w);
            let footprint = max(0.0014,px*depth*0.73);
            let fog = exp(-depth*0.081)*(1.0-smoothstep(13.5,30.0,depth));
            let bandColor = palette(0.5 + 0.47*cos(0.52*world+side*1.5707963+0.23*gates.w));
            let inside = smoothstep(-0.064-footprint,-0.064+footprint,rib) *
                         (1.0-smoothstep(0.115-footprint,0.115+footprint,rib));
            let bevelLight = pg_line(rib+0.036,0.012) + pg_line(rib-0.096,0.006);
            let cap = smoothstep(0.60,0.67,across);
            let facet = 0.027+0.07*cap+0.11*bevelLight+0.072*notch;
            let metal = (bandColor+vec3f(0.035))*facet;
            color = mix(color,metal*fog*gates.x,inside*min(1.0,fog*3.0)*min(1.0,gates.x));
            let spark = pow(0.5+0.5*cos(gates.w*2.3+world*0.53+side*1.5707963),4.0);
            let power = 0.20 + 0.19*spark + 0.23*gates.y;
            let edge = pg_line(rib+0.056,max(0.006,footprint));
            let piping = pg_line(rib-0.031,max(0.011,footprint)) *
                (1.0-smoothstep(0.28,0.30,across));
            let trimLight = (bandColor+vec3f(0.13)) * edge * power +
                (trim*0.74+vec3f(0.16))*piping*(0.53+0.21*gates.y);
            let spill = pg_line(rib+0.05,0.044)*0.064 + pg_line(rib+0.05,0.18)*0.018;
            let jewel = pg_line(across-0.665,0.021)*pg_line(rib-0.013,0.03);
            color += (trimLight + bandColor*glow*spill + (bandColor+vec3f(0.38))*jewel*
                      (0.27 + 0.6*idx + 0.3*gates.y)) * (fog*gates.x);
        }
    }
    // Three curved ribbons bridge the near and far bays. The two borders
    // draw closer together as each ribbon twists into view.
    if rails.x > 0.0 && z < 30.0 {
        let theta = 1.5*angle + 0.27*zWorld + 0.74*rails.w +
            0.18*sin(3.0*angle+rails.w*2.3)*rails.y;
        let tilt = 0.48+0.44*cos(0.94*z+rails.w*1.32);
        let thickness = 0.023 + (0.094+0.053*rails.y)*tilt;
        let d = abs(sin(theta))-thickness;
        let edge = pg_line(d,max(0.007,aa*0.91));
        let cover = 1.0-smoothstep(-aa,aa,d);
        let tint = palette(0.5+0.48*cos(3.0*angle-rails.w+0.41*zWorld));
        let neon = tint*(cover*(0.06+0.12*tilt) + 0.088*glow*pg_line(d,0.092));
        color += (neon + (tint+vec3f(0.16))*edge*0.46) * rails.x *
            haze * (1.0-smoothstep(11.0,30.0,z));
    }
    if boom.x > 0.0 {
        let phase = pg_pass(boom,0.75);
        let spoke = cos(angle*12.0 + boom.w*1.7);
        let radius = 0.12 + 1.95*phase + 0.035*spoke*boom.y;
        let d = radial-radius;
        let w = max(px,0.005+0.006*boom.y);
        let ripple = pg_line(d+0.075,w)*0.43 + pg_line(d+0.128,w*0.65)*0.24;
        let crest = pg_arc(d,w,steel,glow) + trim*ripple;
        color += crest * boom.x * (0.42 + 0.22*spoke);
    }
    if iris.x > 0.0 { color += pg_iris(radial,angle,px,iris); }

    // Each tracer travels in a different lane inside the aperture. Projecting
    // the tails in depth makes them stretch as they pass close to the lens.
    let density = particles.x * (g.detail.x + 1.5*g.accents.z);
    if density > 0.0 && radial > 0.12 {
        let lane = (angle+3.14159265)*15.2788745;
        let seed = fract(floor(lane)*0.61803399 + 0.27);
        let traceZ = (0.35+seed*1.38)/radial;
        let phase = pg_pass(particles,0.92);
        let along = fract(traceZ*0.25+phase+seed*4.1+g.accents.w)-0.5;
        let width = max(px*12.0/radial,0.025);
        let head = pg_line(fract(lane)-0.5,width)*pg_line(along,0.016);
        let tail = pg_line(fract(lane)-0.5,width*0.66)*
            pg_line(along-0.042,0.049+0.032*particles.y);
        color += (palette(seed)+vec3f(0.21))*(head*0.82 + tail*0.26)*density*
            smoothstep(0.12,0.46,radial);
    }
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
