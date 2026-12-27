// Depth-tested planes in the flower's coordinate system. The tracery is
// drawn in front of the outer crown and the halo sits behind all three.
// The eight daughter flowers have their own tilted frames at the tips.
struct Accent {
    @builtin(position) position: vec4f,
    @location(0) local: vec2f,
    @location(1) @interpolate(flat) id: u32,
    @location(2) distance: f32,
};

@vertex
fn accent_vs(@builtin(vertex_index) idx:u32, @builtin(instance_index) instance:u32) -> Accent {
    let quad = array<vec2f,6>(vec2f(-1,-1),vec2f(1,-1),vec2f(1,1),
                              vec2f(-1,-1),vec2f(1,1),vec2f(-1,1))[idx];
    let copy = instance / 11u;
    let index = instance % 11u;
    let id = array<u32,4>(2u,4u,6u,7u)[min(index,3u)];
    let layer = g.layers[id];
    let t = layer.w;
    var local = quad;
    var center = crown_center(1u,copy);
    var world = center;
    if index == 0u {
        local = quad * 0.96;
        let tilt = 0.13 * sin(t*0.71);
        world = center + vec3f(rotate2(local,0.10*t + 0.52*layer.z),0.062 + local.y*tilt);
    } else if index == 1u {
        local = quad * 1.63;
        let phase = select(fract(t*0.61), layer.z, layer.z>0.);
        world = center + vec3f(local, g.bloom.x*(1.0-1.65*phase));
    } else if index == 2u {
        local = quad * 1.85;
        world = crown_center(2u,copy) + vec3f(local,-0.19);
    } else {
        // Same integrated arc as the outer jewel. When the primary crown
        // is hidden, continue to grow the flowers on its invisible stems.
        let pose = g.petals[16u + index - 3u];
        let growth = mix(1.,crown_growth(2u),smoothstep(0.,0.12,g.layers[0].x));
        let angle = pose.y + 0.5*pose.z;
        let radial = vec3f(cos(pose.x),sin(pose.x),0.);
        let tangent = vec3f(-radial.y,radial.x,0.);
        let axis = cos(angle)*radial + sin(angle)*ORR_Z;
        let reach = 0.48*(0.38 + 0.62*growth)*(1.-pose.z*pose.z/24.);
        center = crown_center(2u,copy) + radial*hinge_radius(2u) + axis*reach;
        center += radial*(0.019 + 0.128*layer.z) + ORR_Z*(0.049 + 0.22*layer.z);
        let tilt = 0.43*angle + 0.24*sin(t+f32(index)*2.356);
        let size = (0.14 + 0.062*layer.y) * sqrt(min(1.,layer.x*1.35));
        let spin = select(1.,-1.,index%2u==1u)*(0.51*t+1.08*layer.z);
        local = rotate2(quad, spin);
        world = center + size*(tangent*quad.y + (radial*cos(tilt)+ORR_Z*sin(tilt))*quad.x);
    }
    let clip = project(world);
    return Accent(clip,local,id,clip.w);
}

// Band-limited line response with a soft luminous skirt.
fn accent_line(d:f32,w:f32,px:f32)->f32 {
    let width = max(w,px*0.7);
    let q = d/width;
    return (w/width)/(1.+q*q);
}

// Rotate the closest eighth of the flower onto +X, preserving distance.
fn octant(p:vec2f,angle:f32)->vec2f {
    let turn = 0.78539816;
    let a = floor(angle/turn+0.5)*turn;
    return rotate2(p,-a);
}

fn sacred(p:vec2f, r:f32, a:f32, t:f32, px:f32)->vec3f {
    let k = octant(p,a);
    let lo = vec2f(k.x,abs(k.y));
    // Three interlacing petals from neighboring circles, enclosed by
    // counter-turning octagrams. The central aperture stays open.
    let petals = accent_line(length(lo-vec2f(0.43,0.0))-0.395,0.0031,px)
               + accent_line(length(lo-vec2f(0.304,0.304))-0.395,0.0022,px)
               + accent_line(length(lo-vec2f(0.304,-0.304))-0.395,0.0019,px);
    let spin = 0.32*t;
    let facet = octant(rotate2(p,-spin),a-spin);
    let star = dot(vec2f(facet.x,abs(facet.y)),vec2f(0.7071,0.7071));
    let lattice = accent_line(star-0.61,0.0024,px) + accent_line(star-0.625,0.0015,px)
                + accent_line(k.x-0.46,0.0022,px);
    let beads = accent_line(length(k-vec2f(0.826,0.))-0.026,0.004,px);
    let ring = accent_line(r-0.826,0.0021,px) + accent_line(r-0.331,0.0032,px);
    let tracer = pow(0.5+0.5*cos(8.*a+1.78*t+13.*r),5.);
    let iris = smoothstep(0.15,0.24,r);
    let glass = sqrt(palette(0.5+0.48*sin(8.*a+0.93*t)));
    return iris*((0.19+glass)*(0.5+0.5*tracer)*petals
         + (0.28+sqrt(palette(0.47)))*(0.51*lattice+0.38*ring)
         + (0.58+glass)*beads*0.65);
}

fn energy_ring(r:f32,a:f32,layer:vec4f,px:f32)->vec3f {
    let burst = layer.z>0.;
    let age = select(fract(layer.w*0.61),layer.z,burst);
    let wave = 0.15 + age*(1.96-0.57*age);
    let d = r-wave;
    let head = accent_line(d,0.007,px) + 0.22*accent_line(d,0.031,px);
    let trail = accent_line(d+0.055,0.003,px)+0.5*accent_line(d+0.104,0.004,px);
    let ripple = accent_line(d+0.14+0.038*cos(16.*a+8.*age),0.003,px);
    let pulse = 0.5+0.5*cos(8.*a+layer.w*1.1);
    let color = sqrt(palette(0.12+0.77*age));
    let fade = smoothstep(0.10,0.23,r)*(1.-smoothstep(0.74,1.,age));
    return fade*((color+0.18)*(0.61+0.33*pulse)*head
        + (0.22+sqrt(palette(0.86)))*(0.52*trail+0.28*ripple)*(0.55+0.45*pulse));
}

fn celestial_halo(r:f32,a:f32,layer:vec4f,px:f32)->vec3f {
    let t = layer.w;
    let d = r - 1.044 - 0.061*layer.y - 0.09*layer.z;
    let warp = 0.053*sin(8.*a-0.45*t) + 0.035*cos(16.*a+0.24*t);
    let x = d-warp;
    let rays = pow(0.5+0.5*cos(80.*a-1.1*t + 1.8*sin(8.*a+3.*x)),4.);
    let flare = 0.5+0.5*cos(16.*a+1.2*sin(8.*a-0.47*t)+0.34*t);
    let envelope = exp(-abs(x)*(6.8-3.4*flare))*(1.-smoothstep(0.4,0.62,x));
    let lace = accent_line(x,0.006,px)+0.48*accent_line(d+warp+0.025,0.004,px);
    let tone = sqrt(palette(0.5+0.49*sin(8.*a+0.37*t+4.*x)));
    return smoothstep(0.65,0.88,r)*(tone*(0.18+0.41*rays+0.26*flare)*envelope
        + (0.18+tone)*lace*0.34);
}

fn daughter(p:vec2f,r:f32,a:f32,t:f32,px:f32)->vec3f {
    let k = octant(p,a);
    let gem = vec2f((k.x-0.48)*0.49,k.y);
    let petal = accent_line(length(gem)-0.192,0.024,px);
    let vein = accent_line(abs(gem.x)*0.77+abs(gem.y)-0.123,0.018,px);
    // A second generation of flowers grows around the tip of each petal.
    let tiny = k-vec2f(0.756,0.);
    let floret = octant(tiny,atan2(tiny.y,tiny.x+1e-8));
    let lace = accent_line(length(floret-vec2f(0.086,0.))-0.079,0.013,px);
    let mount = accent_line(r-0.916,0.017,px)+accent_line(r-0.221,0.038,px);
    let center = accent_line(r,0.11,px);
    let glass = sqrt(palette(0.5+0.48*sin(5.6*r+t*0.61)));
    return (0.14+glass)*(0.81*petal+0.56*mount+0.74*lace+0.48*vein)
         + (0.43+glass)*1.28*center;
}

@fragment
fn accent_fs(v:Accent)->@location(0) vec4f {
    let p = v.local;
    let r = length(p);
    let px = max(0.00001,0.5*(length(dpdx(p))+length(dpdy(p))));
    let a = atan2(p.y,p.x+1e-8);
    let layer = g.layers[v.id];
    var color:vec3f;
    switch v.id {
        case 2u: { color = sacred(p,r,a,layer.w,px); }
        case 4u: { color = energy_ring(r,a,layer,px); }
        case 6u: { color = celestial_halo(r,a,layer,px); }
        default: { color = daughter(p,r,a,layer.w,px); }
    }
    let fog = smoothstep(0.10,0.55,v.distance)*(1.-smoothstep(3.7,5.75,v.distance));
    let light = color*layer.x*(0.85+0.34*layer.y)*(0.83+0.41*g.tuning.z);
    return vec4f((light/(1.+0.58*light))*fog*g.lens.x,0.);
}
