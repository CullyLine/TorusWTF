struct Globals {
    screen: vec4f,
    audio: vec4f,
    tuning: vec4f,
    low: vec4f,
    mid: vec4f,
    high: vec4f,
    beat: vec4f,
    mood: vec4f,
    detail: vec4f,
    travel: vec4f,
    eye: vec4f,
    lens: vec4f,
    fx: vec4f,
    accents: vec4f,
    bodies: array<vec4f,16>,
    wave: array<vec4f,32>,
    bars: array<vec4f,9>,
    observer: vec4f,
    forward: vec4f,
    right: vec4f,
    up: vec4f,
    bloom: vec4f,
    framing: vec4f,
    petals: array<vec4f,24>,
    liquid: vec4f,
    // Presence, driven activity, burst progress, local motion clock.
    layers: array<vec4f,8>,
    // Glitch strength, kind, wall clock, seconds per frame.
    distortion: vec4f,
    // Feedback, latched wave strength, radial phase, history requested.
    trace: vec4f,
    // Scene transition kind, progress, history valid, time warp.
    transition: vec4f,
    sky: vec4f,
    sky_mix: vec4f,
    sky_drive: vec4f,
    sky_time: vec4f,
    // Paint time step, history valid, splash age and latched impact.
    paint: vec4f,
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


fn sample_wave(x:f32)->f32 {
    let u=clamp(x,0.0,1.0)*127.0;
    let a=u32(u);
    let b=min(127u,a+1u);
    return mix(g.wave[a/4u][a%4u],g.wave[b/4u][b%4u],fract(u));
}

fn spectrum(x:f32)->f32 {
    let u=clamp(x,0.0,1.0)*35.0;
    let a=u32(u);
    let b=min(35u,a+1u);
    return mix(g.bars[a/4u][a%4u],g.bars[b/4u][b%4u],fract(u));
}

fn rotate2(q:vec2f,a:f32)->vec2f {
    let c=cos(a);
    let s=sin(a);
    return vec2f(q.x*c-q.y*s,q.x*s+q.y*c);
}
