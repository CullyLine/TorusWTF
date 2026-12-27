// Three strands of refracted light thread through the actual liquid skin.
// With the material hidden the inner current remains as a glassy lattice.
fn choir_veins(ray: vec3f, hit: LiquidHit, pixel: f32) -> vec3f {
    let layer = g.layers[4];
    let eye = g.observer.xyz;
    let closest = -dot(eye,ray);
    let rel = eye + closest * ray;
    let shell = 0.55 + 0.065 * layer.y;
    let d = shell*shell - dot(rel,rel);
    let empty = (1.-smoothstep(0.,0.5,g.layers[0].x))*smoothstep(0.,0.02,d);
    let mask = max(hit.coverage,empty);
    if mask < 0.001 {return vec3f(0.);}
    let depth = mix(closest - sqrt(max(0.,d)), min(hit.depth,closest+1.9),hit.coverage);
    let p = eye + depth*ray;
    let t = layer.w;
    let coiled = p*5.9 + sin(p.yzx*3.8+vec3f(t,-t,t*0.6)) + 0.31*sin(p.zxy*6.7-t*0.83);
    let flux = sin(coiled + 0.67*sin(coiled.zxy*1.4+t*0.69));
    let waves = 0.5 + 0.5*cos(coiled.yzx*2.7+vec3f(2.,3.7,5.)*t);
    let width = 0.032 + 0.012*layer.y + 4.5*pixel;
    let core = vec3f(1.) / (1.+flux*flux/(width*width));
    let glow = vec3f(1.) / (1.+flux*flux/0.03);
    let power = (core+0.24*glow)*(0.42+waves*waves);
    let lines = power.x*sqrt(palette(0.05)) + power.y*sqrt(palette(0.54)) + power.z*sqrt(palette(0.94));
    return (lines+vec3f(dot(power,vec3f(0.18))))*mask*layer.x*(0.67+0.31*layer.y);
}

// The expanding rim and infalling disk live on differently tilted planes.
// Test depth against the nearest liquid surface so they can wrap behind it.
fn choir_disk(ray: vec3f, hit: LiquidHit, pixel: f32, gravity: bool) -> vec3f {
    let layer = select(g.layers[5],g.layers[6],gravity);
    let t = layer.w;
    let tilt = select(0.53,1.67,gravity);
    let span = g.up.xyz*tilt + g.right.xyz*(0.51*sin(0.51*t)) + vec3f(0.15,0.19,0.);
    let axis = normalize(-g.forward.xyz+span);
    let angle = dot(ray,axis);
    if angle > -0.035 {return vec3f(0.);}
    let depth = -dot(g.observer.xyz,axis)/angle;
    let p = g.observer.xyz+depth*ray;
    let r = length(p);
    if r>2.53 || r<0.12 {return vec3f(0.);}
    let east = normalize(cross(axis,g.up.xyz));
    let theta = atan2(dot(p,cross(east,axis)),dot(p,east));
    let aa = pixel*depth*0.46 / max(0.1,-angle);
    let visibility = 1.-hit.coverage*smoothstep(hit.depth-0.015,hit.depth+0.015,depth);
    let strength = layer.x*visibility;
    if gravity {
        // Broken trails accelerate as their orbit contracts. Advect a
        // second set of flecks across the disk with the inward current.
        let edge = smoothstep(0.29,0.81,r)*(1.-smoothstep(1.14,1.89,r));
        let scroll = 4.7*t + 17.0*r + 1.41*sin(3.*theta+0.55*t);
        let winding = 5.*theta + scroll;
        let arm = sin(winding);
        let glow = liquid_glint(arm,0.58);
        let vein = liquid_glint(arm,0.067+min(0.19,aa*7.));
        let glints = liquid_glint(sin(19.*theta - 2.4*t + 0.55*scroll),0.13);
        let dusting = pow(0.5+0.5*cos(2.*theta+scroll*0.39),2.);
        let tint = sqrt(palette(0.5+0.46*cos(3.*theta+r*6.+t)));
        let stream = (0.12*glow + vein*(0.32+1.27*glints))*(0.14+dusting);
        return (tint+vec3f(0.24*glints))*edge*strength*stream;
    }
    let age = select(fract(t*0.83),layer.z,layer.z>0.);
    let fade = smoothstep(0.,0.08,age)*(1.-smoothstep(0.78,1.,age));
    let wave = 0.40 + 2.17*age + 0.055*sin(5.*theta+t*1.6+age*4.5);
    let diff = r-wave;
    let width = 0.005+min(0.020,aa);
    let rim = liquid_glint(diff,width) + 0.25*liquid_glint(diff,0.043);
    let echo = liquid_glint(diff+0.069,width) + 0.58*liquid_glint(diff+0.18,width);
    let pulse = 0.5+0.5*cos(7.*theta-2.36*t);
    let primary = sqrt(palette(0.19+0.17*pulse));
    let secondary = sqrt(palette(0.93-0.32*pulse));
    return (rim*(primary+0.16)+echo*secondary*pulse)*strength*fade*(0.55+0.21*layer.y);
}

// The shock front blooms in three dimensions. Longitude-dependent rays
// stretch away from the core through the spaces between ejected bodies.
fn choir_nova(ray: vec3f, hit: LiquidHit) -> vec3f {
    let layer = g.layers[7];
    let t = layer.w;
    let eye = g.observer.xyz;
    let depth = -dot(eye,ray);
    let p = eye+depth*ray;
    let r = length(p);
    let age = select(0.31+0.14*sin(t),layer.z,layer.z>0.);
    let theta = atan2(dot(p,g.up.xyz),dot(p,g.right.xyz)+0.00001);
    let raylen = 0.65 + age*2.45;
    let sweep = 0.74*sin(4.*theta+0.72*t)+0.43*sin(9.*theta-0.4*t);
    let fire = sin(13.*theta+sweep+0.5*r);
    let spines = liquid_glint(fire,0.18);
    let filigree = liquid_glint(sin(47.*theta+1.13*sweep+r),0.09);
    let horizon = (0.54+0.46*spines)*raylen;
    let corona = 1.-smoothstep(0.21,horizon+0.37,r);
    let tails = (spines*0.62+filigree*0.48+0.038)*corona;
    let hot = liquid_glint(r,0.16+0.19*age);
    let core = (0.53+sqrt(palette(0.12)))*hot;
    let rays = (0.15+sqrt(palette(0.49+0.41*sweep*0.8)))*tails;
    let shadow = hit.coverage*smoothstep(hit.depth-0.16,hit.depth,depth);
    return (core+rays)*layer.x*(1.-0.85*shadow);
}

@fragment
fn fs_main(v:Vertex) -> @location(0) vec4f {
    let size = max(1.0, min(g.screen.x,g.screen.y));
    let xy = v.xy * g.screen.xy / size;
    let px = 2.0 / size;
    let ray = normalize(g.forward.xyz * g.observer.w + g.right.xyz * xy.x - g.up.xyz * xy.y);
    // Keep the more distant clouds behind both layers of rising sparks.
    let sky = rotate2(xy, g.eye.z * 0.12) + vec2f(g.forward.x, -g.forward.y) * 0.21;
    let bg = backdrop(sky, px) + embers(ray, px);
    let skin = liquid(ray, px);
    let color = mix(bg, skin.color, skin.coverage);
    let pixel = px/max(0.01,g.observer.w);
    var light = vec3f(0.);
    if g.layers[4].x > 0. { light += choir_veins(ray,skin,pixel); }
    if g.layers[5].x > 0. { light += choir_disk(ray,skin,pixel,false); }
    if g.layers[6].x > 0. { light += choir_disk(ray,skin,pixel,true); }
    if g.layers[7].x > 0. { light += choir_nova(ray,skin); }
    // Use the remaining highlight headroom. A dense arrangement of layers
    // should still preserve the silhouettes of the glass and luminous veins.
    let emission = light*(0.78+0.56*g.tuning.z);
    return vec4f((color+(1.-color)*emission/(0.89+emission))*g.lens.x,1.);
}
