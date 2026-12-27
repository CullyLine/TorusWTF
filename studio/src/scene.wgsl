// Polar streams of independent motes. Smooth beat counters move the particles
// along their trajectories while hats pick out a bright set of short glints.
fn motes(q:vec2f, px:f32, t:f32)->vec3f {
    let radius=length(q);
    if radius<0.075 || radius>2.1 || g.detail.x+g.accents.z<0.001 {return vec3f(0.0);}
    let theta=atan2(q.y,q.x)/6.2831853;
    var flux=vec3f(0.0);
    for(var i=0;i<3;i++){
        let id=f32(i);
        let n=87.0+id*36.0;
        let wind=t*0.026+g.travel.w*0.029+g.travel.y*0.018;
        let line=fract(theta+0.44*id+wind*(id-0.84))*n;
        let seed=fract(vec3f(0.1427,0.5373,0.9189)*(floor(line)+1.0+id*124.0));
        let rnd=fract((seed+dot(seed,seed.zxy+19.19))*seed.yzx);
        let age=fract(rnd.x+t*(0.041+0.077*rnd.z)+g.travel.x*(0.045+0.036*rnd.y)+0.021*g.travel.z+g.accents.w*(0.55+0.75*rnd.z));
        let rad=0.115+age*(1.12+0.71*rnd.z);
        let d=vec2f((fract(line)-0.5)*6.2831853*radius/n,(rad-radius)/(1.0+g.beat.z*1.9));
        let w=max(px*0.52,0.0013+rnd.z*0.0021)*(1.0+0.6*g.beat.y+0.29*g.accents.z);
        let core=1.0/(1.0+dot(d,d)/(w*w));
        let gain=(0.18+0.64*g.audio.z+0.69*g.beat.y+0.92*g.mood.y)*rnd.y;
        flux+=(0.22+palette(rnd.x))*(core*core+0.105*core)*gain*sin(age*3.14159);
    }
    return flux*(g.detail.x+3.0*g.accents.z);
}

fn world(p:vec2f,px:f32,t:f32)->vec3f{
    switch i32(g.tuning.w){
        case 3:{return mandala(p,px,t);}
        case 4:{return flow_field(p,px,t);}
        case 5:{return torus_field(p,px,t);}
        case 6:{return waveform(p,px,t);}
        case 7:{return tunnel(p,px,t);}
        case 8:{return lava(p,px,t);}
        case 9:{return plasma(p,px,t);}
        default:{
            let tilt=select(0.81+0.08*sin(t*0.3),select(0.98,0.69,g.tuning.w>1.5),g.tuning.w>0.5);
            return field(rotate2(p,0.30+0.14*sin(t*0.25))/vec2f(1.0,tilt),px,t);
        }
    }
}

@fragment
fn fs_main(v:Vertex)->@location(0) vec4f {
    let size=max(1.0,min(g.screen.x,g.screen.y));
    let xy=v.xy*g.screen.xy/size;
    let px=2.0/size;
    let zoom=g.tuning.x;
    let t=g.screen.z;
    // Intersect the viewing rays with the tilted plane through the subject.
    let axis=sin(g.eye.xy);
    let ray=rotate2(xy-axis*0.13,-g.eye.z);
    let perspective=clamp(1.0+dot(ray,axis)*0.21,0.58,1.55);
    let q=(ray+axis*dot(ray,axis)*0.42)/(perspective*zoom);
    var color=world(q,px/zoom,t);
    // The two Classic renderers retain the original shared emitter.
    // Every other preset gates its own particles through a named layer.
    if g.tuning.w == 3.0 || g.tuning.w == 8.0 {
        color+=motes(q+axis*0.057,px/zoom,t);
    }
    let light=max(vec3f(0.0),color);
    let tone=sqrt(light/(vec3f(0.54)+light));
    let saturated=max(vec3f(0.0),mix(vec3f(dot(tone,vec3f(0.23,0.64,0.13))),tone,1.16));
    let bg=backdrop(xy,px);
    return vec4f((saturated+bg*(1.0-saturated))*g.lens.x,1.0);
}
