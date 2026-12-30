// Cheap low-resolution advection. Red carries wet thickness, green a
// second pigment, blue the fresh imprint and alpha the flying droplets.
@group(0) @binding(1) var stage:texture_2d<f32>;
@group(0) @binding(2) var linear_sampler:sampler;
@group(0) @binding(3) var old_paint:texture_2d<f32>;

fn deposit(uv:vec2f)->vec3f {
    let c=textureSampleLevel(stage,linear_sampler,uv,0.).rgb;
    let light=0.65*max(c.r,max(c.g,c.b))+dot(c,vec3f(0.08,0.21,0.06));
    return vec3f(light,c.r,c.g);
}

@fragment
fn fs_main(v:Vertex)->@location(0) vec4f {
    let uv=0.5+0.5*v.xy;
    let scale=min(g.screen.x,g.screen.y)/g.screen.xy*0.5;
    let p=(uv-0.5)/scale;
    let t=g.screen.z;
    let dt=g.paint.x;
    let warm=g.paint.y>0.;
    if warm && dt==0. {return textureSampleLevel(old_paint,linear_sampler,uv,0.);}
    let bass=g.audio.x;
    let impact=g.beat.z;
    let excess=max(0.,g.fx.x-1.);

    // Gather a patch of the actual subject. Treat narrow filaments as
    // sources too, without feeding background grain into the next frame.
    var source=deposit(uv)*2.;
    var peak=source.x*0.5;
    var offset=vec2f(0.009,0.);
    for(var i=0;i<12;i++){
        let c=deposit(uv+offset*scale);
        source+=c;
        peak=max(peak,c.x);
        offset=vec2f(-0.809*offset.x-0.741*offset.y,0.741*offset.x-0.809*offset.y);
    }
    source/=14.;
    let light=source.x*0.86+peak*0.14;
    let pool=sin(6.*p.x+2.7*sin(3.8*p.y-t)+0.6*t)+0.67*cos(9.*p.y+3.9*p.x-1.8*t);
    let ink=smoothstep(0.12,0.62,light*(1.+0.17*pool+0.14*impact+0.15*excess));
    let tint=0.46+0.21*pool+0.53*(source.y-source.z)+0.12*sin(13.*p.x-2.*t);

    // Vary downward velocity across narrow channels. Backtrace the old
    // material, letting neighboring rivulets neck down and break apart.
    let x=p.x+0.009*sin(p.y*7.+p.x*6.-t*1.4)+0.008*cos(p.y*11.+p.x*5.+t);
    let phase=x*36.+1.17*sin(x*14.+0.55*t)+0.25*sin(x*64.-0.8*t);
    let lane=0.5+0.5*sin(phase);
    let gutter=smoothstep(0.38,0.79,lane)*(0.61+0.39*sin(x*19.+p.y*5.-2.4*t));
    // Compress a neck, then spread the head laterally as it rolls down.
    let bulge=sin(p.y*23.-t*13.-g.travel.z*9.+x*12.);
    let push=cos(phase)*smoothstep(0.26,0.80,lane)*(0.14+0.31*bulge);
    let velocity=vec2f(0.058*sin(8.*p.y+4.*p.x-1.8*t)+0.068*g.audio.y*cos(9.*p.x-t)-push,
        0.075+gutter*(0.86+0.51*bass+0.49*g.audio.w+0.46*excess));
    let q=uv-velocity*scale*dt;
    let e=vec2f(0.010*sqrt(dt*60.),0.);
    let a=(e+e.yx)*scale;
    let b=(e-e.yx)*scale;
    let prior=textureSampleLevel(old_paint,linear_sampler,q,0.);
    let spread=textureSampleLevel(old_paint,linear_sampler,q+a,0.)+
               textureSampleLevel(old_paint,linear_sampler,q-a,0.)+
               textureSampleLevel(old_paint,linear_sampler,q+b,0.)+
               textureSampleLevel(old_paint,linear_sampler,q-b,0.);
    let old=(0.6*prior+0.1*spread)*select(0.,1.,warm && q.y>=0.);
    let feed=select(1.,1.-exp(-dt*31.),warm);
    let fresh=mix(old.b,source.x,feed);
    let thick=max(old.r*exp(-dt*(2.72-0.89*gutter))-dt*0.17,mix(old.r,ink,feed));
    let dye=mix(old.g,tint,select(1.,feed*smoothstep(0.,0.27,ink),warm));

    // Seed spray on the lit geometry only. Once airborne it travels
    // independently of the moving camera and arcs back under gravity.
    let cell=p*vec2f(14.,12.)+floor((t-g.paint.z)*4.+0.01);
    let dot_pos=fract(cell)-0.5;
    let seed=fract(sin(dot(floor(cell),vec2f(33.13,13.57)))*419.33);
    let dot_shape=1.-smoothstep(0.08,0.37,length(dot_pos));
    let launch=select(0.,ink*dot_shape*step(0.81,seed),g.paint.z==0. && g.paint.w>0.);
    let dir=p/max(length(p),0.1);
    let flight=g.paint.w*(0.93*dir+vec2f(0.23*sin(6.*p.y+t),-0.81))+vec2f(0.,3.5*min(0.6,g.paint.z));
    let start=uv-flight*dt*scale;
    let last_dot=textureSampleLevel(old_paint,linear_sampler,start,0.).a;
    let flying=warm && g.paint.z>0. && g.paint.z<0.65 && all(abs(start-0.5)<vec2f(0.5));
    let spray=max(launch,select(0.,last_dot*exp(-dt*1.5)-0.19*dt,flying));
    return vec4f(thick,dye,fresh,spray);
}
