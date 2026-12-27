// The mandala lives in XY, with the inner crown closest to the lens.
// A second copy lets the camera come to rest at the next flower without a cut.
fn crown_center(layer:u32,copy:u32)->vec3f{
    let z=(1.0-f32(layer))*g.bloom.x-g.bloom.z*f32(copy);
    return vec3f(0.0,0.0,z);
}

fn hinge_radius(layer:u32)->f32 {
    return array<f32,3>(0.145,0.301,0.554)[layer];
}

// Each set of jewels and its mounting share one clock and envelope.
fn crown_drive(layer:u32)->vec4f {
    return g.layers[select(0u,1u,layer==1u)];
}

fn crown_growth(layer:u32)->f32 {
    return sqrt(clamp(crown_drive(layer).x,0.,1.));
}

fn project(world:vec3f)->vec4f {
    let delta=world-g.observer.xyz;
    let depth=dot(delta,g.forward.xyz);
    let local=vec2f(dot(delta,g.right.xyz),dot(delta,g.up.xyz));
    let frameScale=min(g.screen.x,g.screen.y)/g.screen.xy;
    // WebGPU uses [0,w] clip depth. Near enough to inspect a jewel up close.
    let z=(depth-0.012)*(7.0/6.988);
    return vec4f((local*g.observer.w+g.framing.xy*depth)*frameScale,z,depth);
}

fn crystal_tone(color:vec3f,world:vec3f)->vec3f{
    let d=distance(world,g.observer.xyz);
    let fade=1.0-smoothstep(3.65,6.02,d);
    let light=max(color,vec3f(0.0));
    let ldr=sqrt(light/(vec3f(0.53)+light));
    let sat=mix(vec3f(dot(ldr,vec3f(0.22,0.66,0.12))),ldr,1.29);
    let fog=g.lens.y*select(0.0,1.0,g.lens.z>0.5)*vec3f(0.018,0.024,0.056);
    return g.lens.x*mix(fog,max(sat,vec3f(0.0)),fade);
}

@fragment
fn sky_fs(v:Vertex)->@location(0) vec4f {
    let size=min(g.screen.x,g.screen.y);
    let xy=v.xy*g.screen.xy/size;
    // The distant nebula tracks the camera at a fraction of the near drift.
    let pan=vec2f(g.forward.x,-g.forward.y)*0.27;
    let bank=atan2(g.right.y,g.right.x);
    let ray=rotate2(xy,-bank*0.36)*(1.0+0.28*g.bloom.w);
    let sky=backdrop(ray+pan,2.0/size);
    return vec4f(sky*g.lens.x,1.0);
}

struct Spark {
    @builtin(position) clip: vec4f,
    @location(0) corner: vec2f,
    @location(1) tint: vec3f,
};

// Small, depth-tested billboards spiral between the physical crowns. Using
// world coordinates keeps their parallax attached during a camera transit.
@vertex
fn spark_vs(@builtin(vertex_index) idx:u32,@builtin(instance_index) id:u32)->Spark{
    let quad=array<vec2f,6>(vec2f(-1,-1),vec2f(1,-1),vec2f(1,1),
                             vec2f(-1,-1),vec2f(1,1),vec2f(-1,1))[idx];
    let n=f32(id%960u);
    let h=fract(vec3f(n+7.0)*vec3f(0.1031,0.11369,0.13787));
    let seed=h+dot(h,h.yzx+17.71);
    let rng=fract((seed.xxy+seed.yzz)*seed.zyx);
    let layer=u32(n)%3u;
    let copy=id/960u;
    let drive=g.layers[3];
    let t=drive.w;
    let theta=6.2831853*rng.y+(t*0.21+drive.z*0.86)*(rng.z+0.26)*select(1.,-1.,layer==1u);
    let u=fract(rng.x+0.075*t+0.66*g.accents.w);
    let spread=hinge_radius(layer)+0.04+u*(0.43+0.57*rng.y)+drive.z*(0.24+0.52*rng.z);
    let z=(rng.z-0.5)*1.57+0.18*sin(4.0*theta+t*0.51);
    let center=crown_center(layer,copy)+vec3f(spread*cos(theta),spread*sin(theta),z);
    let lens=center-g.observer.xyz;
    let d=dot(lens,g.forward.xyz);
    let focal=max(0.12,g.observer.w);
    let scale=max(0.009+0.015*rng.x,4.8*d/(min(g.screen.x,g.screen.y)*focal));
    let radius=scale*(1.+0.55*drive.y+0.2*g.accents.z);
    let world=center+(g.right.xyz*quad.x+g.up.xyz*quad.y)*radius;
    let weight=sin(u*3.14159)*smoothstep(0.09,0.59,d)*(1.-smoothstep(3.38,5.65,d));
    let intensity=(g.detail.x+1.8*g.accents.z)*g.lens.x*drive.x*(0.90+0.82*drive.y);
    let c=weight*intensity*(0.19+sqrt(palette(rng.x)))*(0.23+0.76*rng.z);
    return Spark(project(world),quad,c);
}

@fragment
fn spark_fs(v:Spark)->@location(0) vec4f{
    let r=dot(v.corner,v.corner);
    let point=(1.0-smoothstep(0.4,1.0,r))/(1.0+21.0*r);
    return vec4f(v.tint*point*(0.76+0.81*point),0.);
}


// Fine wires join successive crowns. Each is a depth-tested ribbon with
// constant apparent width, so the silhouette stays fine at a grazing angle.
struct Thread {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
    @location(1) tint:vec3f,
};

fn silk_path(u:f32,id:u32)->vec3f{
    let sector=(id/2u)%8u;
    let wing=select(-1.,1.,id%2u==0u);
    let spread=sin(u*3.14159265);
    let t=g.layers[5].w;
    if id<96u{
        let layer=(id/16u)%3u;
        let anchor=crown_center(layer,id/48u);
        let spin=f32(sector)*0.78539816+select(0.11,-0.14,layer==1u)*t;
        let r0=hinge_radius(layer);
        let r1=array<f32,3>(0.301,0.554,1.09)[layer];
        let phase=sin(spin*2.+0.94*t);
        let r=mix(r0,r1,u)+0.045*spread*sin(6.28*u+phase);
        let arc=0.392699+wing*spread*(0.315+0.08*g.layers[5].y);
        let a=spin+arc+0.18*sin(3.14159265*u+0.6*t)*spread;
        let z=select(-g.bloom.x*u,-0.028*u,layer==2u)+spread*(0.128*phase+0.044);
        return anchor+vec3f(r*cos(a),r*sin(a),z);
    }
    // A double helix of luminous threads unfolds on the way out.
    let lane=f32((id-96u)/16u);
    let origin=f32(sector)*0.78539816;
    let r=0.97+0.18*sin(12.566*u+2.0*origin+0.47*t)+0.078*lane;
    let angle=origin+wing*(4.4*u+0.13*t)
        +0.14*sin(u*12.+0.49*t+0.86*lane)+lane*0.036;
    let z=-g.bloom.x-u*(g.bloom.z-2.*g.bloom.x);
    return vec3f(r*cos(angle),r*sin(angle),z);
}

@vertex
fn silk_vs(@builtin(vertex_index) idx:u32,@builtin(instance_index) id:u32)->Thread{
    let corner=array<vec2f,6>(vec2f(0,-1),vec2f(1,-1),vec2f(1,1),vec2f(0,-1),vec2f(1,1),vec2f(0,1))[idx%6u];
    let u=(f32(idx/6u)+corner.x)/48.;
    let center=silk_path(u,id);
    var clip=project(center);
    let aim=project(silk_path(u+0.002,id));
    let v=(aim.xy*clip.w-clip.xy*aim.w)*g.screen.xy;
    let norm=vec2f(-v.y,v.x)/max(length(v),0.000001);
    let wide=id>=96u;
    let width=select(2.14,2.86,wide);
    let delta=corner.y*norm*clip.w*2.0*width/g.screen.xy;
    clip=vec4f(clip.xy+delta,clip.zw);
    let face=f32((id/16u)%3u);
    let seed=f32(id%48u)*0.392699;
    let drive=g.layers[5];
    let pulse=0.5+0.5*cos(7.2*u+seed-2.36*drive.w-5.6*drive.z);
    let trace=pow(pulse,10.);
    let color=0.13+sqrt(palette(0.5+0.5*sin(1.6*face+seed+2.0*u)));
    let strength=select(
        (0.35+0.61*trace+0.13*drive.y)*(1.-smoothstep(3.62,5.37,clip.w)),
        (0.39+0.57*trace+0.22*drive.y)*smoothstep(0.34,0.57,g.bloom.y)*(1.-smoothstep(0.78,0.94,g.bloom.y))*sin(3.14159265*u),
        wide);
    return Thread(clip,vec2f(corner.y,u),color*(strength*g.lens.x*drive.x)*smoothstep(0.04,0.25,clip.w));
}
@fragment
fn silk_fs(v:Thread)->@location(0) vec4f{
    let d=v.uv.x*v.uv.x;
    let profile=max(0.,1.-d)/(1.+6.5*d);
    return vec4f(profile*v.tint,0.);
}
