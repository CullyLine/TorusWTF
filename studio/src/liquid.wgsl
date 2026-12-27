// One smooth distance field, with two levels of pairwise unions in each
// voice and two between voices. The derivative of the polynomial smooth
// minimum gives the same weights for the normals and the molten pigments.
struct LiquidBlend {
    d: f32,
    weights: vec4f,
};

fn liquid_join(d: vec4f, k: f32) -> LiquidBlend {
    let h = clamp(0.5 + (d.yw - d.xz)*(0.5/k), vec2f(0.), vec2f(1.));
    let pair = mix(d.yw,d.xz,h) - k*h*(1.-h);
    let f = clamp(0.5 + (pair.y-pair.x)*(0.5/k),0.,1.);
    return LiquidBlend(mix(pair.y,pair.x,f) - k*f*(1.-f),
        vec4f(h.x,1.-h.x,h.y,1.-h.y)*vec4f(f,f,1.-f,1.-f));
}

// Project all four nodes onto the ray once. The trace then needs just
// one scalar depth per step, independent of the camera orientation.
struct LiquidRay {
    along: vec4f,
    transverse2: vec4f,
    radii: vec4f,
};

// An absent node must not melt into a nearby visible volume. Keep
// its distance outside the support of every polynomial join.
fn liquid_radii(r: vec4f) -> vec4f {
    return select(vec4f(-0.25), r, r>vec4f(0.));
}

fn liquid_project(ray: vec3f, i: u32) -> LiquidRay {
    let a = g.bodies[i];
    let b = g.bodies[i+1u];
    let c = g.bodies[i+2u];
    let d = g.bodies[i+3u];
    let x = vec4f(a.x,b.x,c.x,d.x) - g.observer.x;
    let y = vec4f(a.y,b.y,c.y,d.y) - g.observer.y;
    let z = vec4f(a.z,b.z,c.z,d.z) - g.observer.z;
    let along = x*ray.x + y*ray.y + z*ray.z;
    let transverse2 = max(vec4f(0.),x*x + y*y + z*z - along*along);
    return LiquidRay(along,transverse2,liquid_radii(vec4f(a.w,b.w,c.w,d.w)));
}

fn liquid_min(v: vec4f) -> f32 {
    return min(min(v.x,v.y),min(v.z,v.w));
}

fn liquid_span(v: LiquidRay) -> vec2f {
    // Each smooth join can only lower distance by k/4. Expand by the
    // sum along a branch (0.105) plus a small antialiasing margin.
    let r = max(vec4f(0.),v.radii + 0.119);
    let disc = r*r - v.transverse2;
    let root = sqrt(max(vec4f(0.),disc));
    let front = select(vec4f(100.),v.along-root,disc>=vec4f(0.));
    let back = select(vec4f(100.),-v.along-root,disc>=vec4f(0.));
    return vec2f(liquid_min(front),liquid_min(back));
}

// At internal silhouettes the rear lobe fills the rest of the pixel.
// Don't fade a grazing front lobe against empty space in that case.
fn liquid_behind(v: LiquidRay, depth: f32) -> bool {
    let centers = select(vec4f(-1.),v.along, v.transverse2 < max(v.radii, vec4f(0.))*v.radii);
    return any(centers > vec4f(depth) + 0.45*v.radii);
}

fn liquid_distance(v: LiquidRay, depth: f32) -> f32 {
    let z = v.along - depth;
    return liquid_join(sqrt(v.transverse2 + z*z) - v.radii,0.12).d;
}

struct LiquidSurface {
    normal: vec3f,
    d: f32,
    weights: vec3f,
};

fn liquid_gradient(p: vec3f, i: u32) -> LiquidSurface {
    let a = p - g.bodies[i].xyz;
    let b = p - g.bodies[i+1u].xyz;
    let c = p - g.bodies[i+2u].xyz;
    let d = p - g.bodies[i+3u].xyz;
    let len = vec4f(length(a),length(b),length(c),length(d));
    let radii = vec4f(g.bodies[i].w,g.bodies[i+1u].w,g.bodies[i+2u].w,g.bodies[i+3u].w);
    let blend = liquid_join(len-liquid_radii(radii),0.12);
    let w = blend.weights / max(len,vec4f(0.00001));
    return LiquidSurface(a*w.x + b*w.y + c*w.z + d*w.w,blend.d,
        vec3f(blend.weights.x,blend.weights.y+blend.weights.z,blend.weights.w));
}

fn liquid_clearance(p: vec3f) -> f32 {
    return liquid_join(vec4f(liquid_gradient(p,0u).d,liquid_gradient(p,4u).d,
        liquid_gradient(p,8u).d,liquid_gradient(p,12u).d),0.09).d;
}

fn liquid_glint(x: f32, width: f32) -> f32 {
    let d = x/width;
    return 1./(1.+d*d);
}

fn liquid_skin(p: vec3f, n: vec3f, ray: vec3f, voices: vec4f, parts: vec3f) -> vec3f {
    let facing = clamp(-dot(n,ray),0.,1.);
    let edge = 1.-facing;
    let reflected = reflect(ray,n);
    let sun = normalize(vec3f(-0.62,0.83,0.51));
    let ndl = dot(n,sun);
    let exposure = smoothstep(-0.045,0.195,liquid_clearance(p + sun*0.37));
    let cavity = smoothstep(-0.035,0.156,liquid_clearance(p + n*0.17));
    let key = max(0.,ndl)*exposure;
    let pulse = dot(parts,vec3f(g.layers[0].y, g.layers[1].y, dot(voices,g.liquid)));
    let clocks = vec3f(g.layers[0].w, g.layers[1].w, g.layers[2].w);
    let glow = 0.33 + 1.56*g.tuning.z;

    // Advect pigment below the clear skin. Refraction bends the strands
    // around the silhouette, while the two flows advance with different
    // musical phases. Neither depends on screen position.
    // Blend periodic offsets rather than absolute times. Otherwise a
    // long-running set could spin the pigment rapidly at a moving seam.
    let phase = 0.61 * dot(parts, sin(clocks*0.84)) + 0.51 * dot(parts, sin(clocks*0.42));
    let flow = 0.72 * dot(parts, cos(clocks*1.21)) + 0.34 * dot(parts, sin(clocks*0.77));
    let seed = dot(voices,vec4f(0.13,0.74,0.44,0.97));
    let q = p + refract(ray,n,0.71)*(0.055+0.038*facing);
    let eddy = sin(q.yzx*4.2 + vec3f(phase,-flow,flow) + 1.12*sin(q.zxy*3.9 - phase));
    let stream = q*5.8 + (0.65+0.92*g.tuning.y)*eddy + 0.22*sin(q.zxy*11.7 + eddy*2.7);
    let striation = stream.y + 0.59*stream.x - 0.37*stream.z + 0.53*sin(stream.z+flow);
    let interference = 0.5+0.5*cos(3.14159*seed + 1.8*edge + 0.97*sin(striation+flow));
    let mineral = palette(interference);
    let fire = palette(0.5 + 0.5*sin(striation*0.62 + 2.6*seed + 0.53*phase));
    let rim = palette(0.5 + 0.5*sin(6.2*edge + 2.5*seed + eddy.x));
    // Fold a second, shallower layer of fine ribbons around the slow
    // deep current. A dark line alongside the hot edge separates folds.
    let whorl = 0.72*sin(stream.yzx*1.73 + 0.61*sin(stream.zxy*3.1+phase));
    let marble = striation*2.68 + whorl.y + whorl.z + 0.26*sin(4.3*stream.x + whorl.x) - phase;
    let vein = sin(marble);
    let molten = liquid_glint(vein,0.31);
    let thread = liquid_glint(vein+0.14,0.095);
    let filaments = liquid_glint(sin(marble*2.0+0.87),0.14);
    let flare = 0.5 + 0.5*sin(stream.z*2.3 + 2.5*flow + stream.y);
    let flame = (0.43*molten + thread*(0.72+0.47*pulse) + 0.21*filaments) * (0.32+flare*flare);

    let backlight = max(0.,-ndl);
    let glass = (0.014 + 0.38*key*key + 0.13*backlight*backlight)*(0.75+0.32*pulse);
    var color = mineral*glass + fire*(0.016 + (0.24+0.2*pulse)*edge);
    color *= 0.29 + 0.71*smoothstep(-0.52,0.49,vein);
    color += (fire*0.69 + rim*0.22)*flame*glow*(0.82+0.93*pulse);
    color += (0.12+0.5*fire)*liquid_glint(vein-0.64,0.046)*flare*0.4*glow;
    color += rim*edge*edge*(0.73+0.31*pulse)*glow;
    color *= 0.23 + 0.77*cavity;

    // Curved studio light reflections. The narrow strip follows the high
    // percussion. The large softbox and cool backlight reveal deep folds.
    let spec = max(0.,dot(reflected,sun));
    let sheet = reflected.y + 0.18*reflected.x - 0.72;
    let strip = (liquid_glint(sheet,0.037) + 0.43*liquid_glint(sheet-0.099,0.015))
        * smoothstep(-0.17,0.51,reflected.z);
    let box = 0.21*pow(spec,14.) + 3.84*pow(spec,168.);
    let side = max(0.,dot(reflected,normalize(vec3f(0.84,-0.24,-0.61))));
    let kick = max(0.,dot(reflected,normalize(vec3f(-0.43,-0.79,-0.22))));
    let sheen = 0.5+0.5*cavity;
    let pearl = mix(vec3f(1.),rim,0.38);
    color += pearl*(box*exposure + (1.02+0.74*pulse)*strip)*sheen;
    color += (fire+0.19)*pow(side,16.)*sheen*(1.3+0.77*pulse);
    color += (mineral+0.12)*pow(kick,35.)*sheen*(0.5+0.86*pulse);
    let tone = pow(color/(0.73+color),vec3f(0.58));
    let luma = dot(tone,vec3f(0.23,0.64,0.13));
    return max(vec3f(0.),mix(vec3f(luma),tone,1.14));
}

struct LiquidHit {
    color: vec3f,
    coverage: f32,
    depth: f32,
};

fn liquid(ray: vec3f, px: f32) -> LiquidHit {
    let miss = LiquidHit(vec3f(0.),0.,100.);
    if g.layers[0].x+g.layers[1].x+g.layers[2].x+dot(g.liquid,vec4f(1.)) <= 0.0 { return miss; }
    let origin = g.observer.xyz;
    let axis = -dot(origin,ray);
    if axis < 0. || dot(origin,origin) - axis*axis > 1.87*1.87 { return miss; }
    let a = liquid_project(ray,0u);
    let b = liquid_project(ray,4u);
    let c = liquid_project(ray,8u);
    let d = liquid_project(ray,12u);
    let span = min(min(liquid_span(a),liquid_span(b)),min(liquid_span(c),liquid_span(d)));
    var depth = max(0.,span.x);
    if depth > -span.y { return miss; }
    let pixel = clamp(px*axis/g.observer.w,0.0002,0.02);
    var closest = 100.;
    var hit = depth;
    // Allow long grazing paths over a foreground lobe before hitting a
    // second one. Most rays finish well before this upper bound.
    for (var i=0; i<48; i++) {
        let distances = vec4f(liquid_distance(a,depth),liquid_distance(b,depth),
                              liquid_distance(c,depth),liquid_distance(d,depth));
        let gap = liquid_join(distances,0.09).d;
        if gap < closest {
            closest = gap;
            hit = depth;
        }
        if gap < 0.12*pixel { break; }
        depth += gap;
        if depth > -span.y { break; }
    }
    if closest > 0.64*pixel { return miss; }
    let p = origin + ray*hit;
    let l = liquid_gradient(p,0u);
    let m = liquid_gradient(p,4u);
    let h = liquid_gradient(p,8u);
    let v = liquid_gradient(p,12u);
    let w = liquid_join(vec4f(l.d,m.d,h.d,v.d),0.09).weights;
    let grad = l.normal*w.x + m.normal*w.y + h.normal*w.z + v.normal*w.w;
    let parts = l.weights*w.x + m.weights*w.y + h.weights*w.z + v.weights*w.w;
    let n = normalize(grad - 0.00001*ray);
    // The projected distance to tangency gives subpixel edge coverage
    // without tracing multiple samples over the entire stage.
    let slope = max(0.,-dot(n,ray));
    var coverage = 1.-smoothstep(-0.64,0.64,(closest-0.11*slope*slope)/pixel);
    if coverage < 1. && (liquid_behind(a, hit) || liquid_behind(b, hit)
        || liquid_behind(c, hit) || liquid_behind(d, hit)) {
        coverage = 1.;
    }
    let visibility = dot(parts, vec3f(g.layers[0].x,g.layers[1].x,max(g.layers[2].x,dot(w,g.liquid))));
    return LiquidHit(liquid_skin(p,n,ray,w,parts),coverage*smoothstep(0.,0.29,visibility),hit);
}
