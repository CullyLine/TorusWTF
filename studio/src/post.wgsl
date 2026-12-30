// All lenses read the same full-resolution stage. The unprocessed path costs
// one tap even with a style selected, so zero is a true dry signal.
@group(0) @binding(1) var image:texture_2d<f32>;
@group(0) @binding(2) var filtering:sampler;
@group(0) @binding(3) var previous:texture_2d<f32>;
@group(0) @binding(4) var echoes:texture_2d_array<f32>;
fn mirror_uv(p:vec2f)->vec2f {
    let uv=p*min(g.screen.x,g.screen.y)/g.screen.xy*0.5+0.5;
    return 1.0-abs(1.0-fract(uv*0.5)*2.0);
}
fn past(p:vec2f)->vec3f {
    return textureSampleLevel(previous,filtering,mirror_uv(p),0.0).rgb;
}
fn tap(p:vec2f)->vec3f {
    return textureSampleLevel(image,filtering,mirror_uv(p),0.0).rgb;
}
fn hash_cell(p:vec2f)->vec2f {
    let h=fract(p.xyx*vec3f(0.1031,0.1030,0.0973));
    let r=h+dot(h,h.yzx+33.33);
    return fract((r.xx+r.yz)*r.zy);
}
fn luma(c:vec3f)->f32{return dot(c,vec3f(0.24,0.65,0.11));}
fn edge_at(p:vec2f,px:f32)->f32{
    let e=vec2f(px,0.0);
    return length(tap(p+e)-tap(p-e))+length(tap(p+e.yx)-tap(p-e.yx));
}
fn glass(p:vec2f,t:f32)->vec2f{
    let a=sin(p.yx*14.1+t)*0.43+cos(p*8.7-t*0.41)*0.41;
    return sin(a*3.0+p*11.0+vec2f(t,-0.71*t));
}
fn styled(p:vec2f,c:vec3f,px:f32,amt:f32)->vec3f {
    let t=g.screen.z;
    let r=length(p);
    let v=p/max(0.001,r);
    let angle=atan2(p.y,p.x);
    let power=max(0.0,amt-1.0);
    switch i32(g.lens.w){
        case 1:{
            let q=p*vec2f(73.0,49.0);
            let seed=hash_cell(vec2f(floor(q.x),1.0));
            let scan=fract(q.y*0.026-t*(0.29+seed.x*0.18)+seed.y);
            let lit=pow(1.0-scan,6.0);
            let sub=fract(q);
            let bit=hash_cell(floor(q)+floor(sub*vec2f(4.0,6.0))+floor(t*5.0)).x;
            let glyph=step(0.39,bit)*step(sub.x,0.78)*step(sub.y,0.89);
            let line=edge_at(p,px*1.5);
            let light=luma(c)*1.37+0.39*line;
            return vec3f(0.14,1.0,0.49)*(light*(0.57+glyph)+lit*glyph*0.39)+vec3f(lit*light);
        }
        case 2:{
            let w=px*(5.0+6.0*amt);
            let cell=floor(p/w);
            let center=(cell+0.5)*w;
            let check=fract(dot(cell,vec2f(0.5)));
            let color=max(tap(center),0.74*tap(center+w*0.28));
            return floor(color*6.0+0.28+check*0.75)/6.0;
        }
        case 3:{
            let line=smoothstep(0.13,0.63,edge_at(p,px*(1.1+power)));
            let poster=floor(c*6.0+0.58)/5.0;
            return mix(poster,vec3f(0.05,0.025,0.095),line*0.87)+0.27*c;
        }
        case 4:{
            let grid=p*(8.0-power*3.0);
            var d=vec2f(1.0);
            var best=3.0;
            for(var i=-1;i<=1;i++){
                for(var j=-1;j<=1;j++){
                    let cell=floor(grid)+vec2f(f32(i),f32(j));
                    let delta=grid-cell-0.5-0.33*sin(t*0.44+hash_cell(cell)*6.283);
                    let dist=dot(delta,delta);
                    if dist<best {best=dist;d=delta;}
                }
            }
            let roundness=sqrt(max(0.0,1.0-2.2*best));
            let gloss=pow(max(0.0,dot(vec3f(d*1.47,roundness),vec3f(-0.38,-0.56,0.736))),26.0);
            let lens=tap(p-d*roundness*0.097);
            return lens*(0.63+0.65*roundness)+gloss*(0.068+0.45*luma(lens))+0.22*c;
        }
        case 5:{
            let spin=0.12*t+0.065*g.travel.x;
            let sector=0.78539816;
            let a=abs(fract((angle+spin)/sector+0.5)-0.5)*sector;
            let q=rotate2(vec2f(r,0.0),a+0.21*sin(spin)+0.42*r+0.16*g.audio.y);
            let flower=tap(q);
            let petal=tap(rotate2(q,-0.41)*(1.14+0.17*sin(8.0*a+spin)));
            let halo=tap(rotate2(q,0.7)*(0.72+0.052*g.beat.z));
            return flower*0.83+petal.gbr*0.42+halo.brg*(0.32+0.25*power);
        }
        case 6:{
            var q=rotate2(p,t*0.083);
            var light=vec3f(0.0);
            let normal=vec2f(0.8660254,0.5);
            for(var i=0;i<4;i++){
                q=abs(q);
                q-=2.0*min(0.0,dot(q-vec2f(0.7,0.0),normal))*normal;
                light+=tap(q-vec2f(0.75,0.24))*pow(0.57,f32(i));
                q=rotate2((q-vec2f(0.87,0.42))*1.8,0.52+0.08*sin(t*0.21));
            }
            return light*0.65+c*0.19;
        }
        case 7:{
            let ripple=sin(r*28.0-3.0*t-g.travel.x*2.1);
            let q=rotate2(p,0.27/(0.24+r)+0.23*g.beat.z)+v*0.046*ripple;
            let ring=pow(0.5+0.5*ripple,14.0);
            return tap(q)*0.82+tap(q*(0.73+0.04*ripple)).gbr*0.38+
                (palette(fract(r*0.61))+0.1)*ring*(0.055+0.34*g.beat.z)/(0.84+r);
        }
        case 8:{
            let flow=glass(p,t*0.63);
            let q=p+flow*0.043;
            let caustic=pow(max(0.0,1.0-abs(flow.x+flow.y)),7.0);
            let color=vec3f(tap(q-0.006*flow).r,tap(q).g,tap(q+0.006*flow).b);
            return color*vec3f(0.68,1.07,1.11)+vec3f(0.28,0.91,0.85)*caustic*(0.057+luma(c));
        }
        case 9:{
            var glow=vec3f(0.0);
            for(var i=0;i<3;i++){
                let scale=22.0+13.0*f32(i);
                let cell=floor(p*scale);
                let rand=hash_cell(cell+f32(i));
                let center=(cell+0.5+0.38*sin(rand*6.28+t*(0.83+g.audio.z*0.01)+g.travel.y*0.31))/scale;
                let d=(p-center)*scale;
                let near=tap(center);
                let sparkle=(0.012+edge_at(center,0.012)*0.38+luma(near))*(0.81+1.6*g.beat.y);
                glow+=(palette(rand.x)+0.31+near)*sparkle/(1.0+dot(d,d)*122.0);
            }
            return c*0.73+glow;
        }
        case 11:{ return paint_spill(p,c,px,amt); }
        default:{
            let ribbon=vec2f(cos(6.1*p.y+0.57*t),sin(4.0*p.x+0.26*t));
            var haze=vec3f(0.0);
            for(var i=-5;i<=5;i++){
                let offset=0.019*f32(i);
                let q=p+offset*ribbon+vec2f(offset*offset*3.0,0.0);
                haze+=vec3f(tap(q+0.014*ribbon).r,tap(q).g,tap(q-0.016*ribbon).b);
            }
            return c*0.44+haze*vec3f(0.094,0.074,0.112);
        }
    }
}
fn process(p:vec2f,size:f32)->vec3f {
    var color=tap(p);
    if g.observer.w>0.0 && g.tuning.z>0.001{
        // Local light spill from bright inlays and tips only. Keep the
        // background dark and the fine facets legible during a close pass.
        var haze=vec3f(0.0);
        var axis=vec2f(0.006,0.0);
        for(var i=0;i<12;i++){
            let c=tap(p+axis*(1.0+0.46*f32(i)));
            haze+=c*c*smoothstep(0.13,0.52,max(c.x,max(c.y,c.z)));
            axis=vec2f(-0.737369*axis.x-0.67549*axis.y,0.67549*axis.x-0.737369*axis.y);
        }
        color+=haze*(0.165*g.tuning.z)*(1.-color);
    }
    if g.lens.w>0.5 && g.fx.x>0.0001 {
        let layer=styled(p,color,2.0/size,g.fx.x);
        color=mix(color,layer,min(1.0,g.fx.x))*(1.0+0.25*max(0.0,g.fx.x-1.0));
    }
    if g.accents.x>0.0001{
        let aperture=(0.007+0.016*length(p))*g.accents.x;
        var bokeh=vec3f(0.0);
        for(var i=0;i<12;i++){
            let a=f32(i)*2.399963;
            bokeh+=tap(p+vec2f(cos(a),sin(a))*aperture*sqrt((f32(i)+1.0)/12.0));
        }
        color=mix(color,bokeh/12.0,min(0.9,g.accents.x));
    }
    color+=vec3f(0.28,0.31,0.36)*g.accents.y;
    if g.fx.y!=0.0{
        let axis=vec3f(0.57735027);
        let spin=6.2831853*g.fx.y;
        color=color*cos(spin)+cross(axis,color)*sin(spin)+axis*dot(axis,color)*(1.0-cos(spin));
    }
    return color;
}

// Read two neighboring captures from the six-tap delay at 10 frames/sec.
fn delay(p:vec2f,lag:f32)->vec3f {
    let x=g.sky_time.w-lag+6.0;
    let i=i32(floor(x))%6;
    let uv=mirror_uv(p);
    return mix(textureSampleLevel(echoes, filtering, uv, i, 0.0).rgb,
               textureSampleLevel(echoes, filtering, uv, (i+1)%6, 0.0).rgb,fract(x));
}

fn ghosts(p:vec2f,c:vec3f)->vec3f {
    let r=length(p);
    let spin=g.sky.w+0.13*sin(g.sky_time.x*0.21)+0.12*g.sky_drive.x;
    let near=rotate2(p,spin+0.19)/(g.sky.z*(1.45+0.50*g.sky.y+0.15*g.sky_drive.x));
    let far=rotate2(p,-spin-0.39)/(g.sky.z*(1.98+1.61*g.sky.y+0.25*g.sky_drive.y));
    let a=delay(near,1.8)*g.sky_mix.x;
    let b=delay(far,4.8)*g.sky_mix.y;
    let veil=smoothstep(0.20,1.08,r)*(1.0-smoothstep(0.03,0.38,luma(c)));
    return c+veil*g.lens.y*(0.49*a+0.39*b.gbr)*min(1.5,g.sky.x);
}

fn warp(p:vec2f,tick:f32,mode:i32,amt:f32)->vec2f {
    let band=hash_cell(vec2f(floor(p.y*15.0+tick*7.0),tick));
    switch mode {
        case 0:{
            let line=hash_cell(vec2f(floor(p.y*83.0),tick));
            let jump=(band.x-0.5)*0.88*step(0.63,band.y)+(line.x-0.5)*0.23*step(0.81,line.y);
            return p+vec2f(amt*jump,0.0);
        }
        case 2:{
            let roll=fract(0.4*p.y+g.distortion.z*1.6)-0.5;
            let tear=exp(-270.0*roll*roll)*(0.18+0.06*sin(140.0*roll));
            return p+amt*vec2f(tear+0.012*sin(p.y*110.0+tick*42.0),0.06*(fract(tick*0.375)-0.5));
        }
        case 4:{
            // Split radial shards into mirrored facets around moving fault lines.
            let r=length(p);
            let a=atan2(p.y,p.x);
            let id=floor(vec2f(a*2.3+0.7*floor(r*4.0),r*4.0+0.23*sin(9.0*a)));
            let seed=hash_cell(id+floor(tick*0.42));
            let q=rotate2(p,amt*(seed.x-0.5)*1.4)*(1.0+amt*0.43*(seed.y-0.5));
            return mix(p,vec2f(select(q.x,-q.x,seed.x>0.8),q.y),min(1.0,amt*2.0));
        }
        default: { return p; }
    }
}

fn scene_change(p:vec2f,c:vec3f)->vec3f {
    let t=smoothstep(0.0,1.0,g.transition.y);
    let r=length(p);
    let far=length(g.screen.xy)/min(g.screen.x,g.screen.y);
    if g.transition.x<1.5 {
        let cell=floor(p*90.0);
        let seed=hash_cell(cell);
        let cut=0.1+0.8*seed.x;
        let u=smoothstep(cut-0.10,cut+0.10,t);
        let old=past(p+(seed-0.5)*t*0.42);
        return mix(old,c,u)+old*0.84*u*(1.0-u);
    }
    if g.transition.x<2.5 {
        let radius=(1.0-t)*far;
        let q=rotate2(p,3.2*t/(0.48+r))/max(0.03,1.0-0.96*t);
        return mix(past(q),c,smoothstep(radius-0.14,radius+0.04,r));
    }
    let edge=r-mix(-0.18,far+0.16,t);
    let rim=exp(-abs(edge)*24.0);
    let prev=past(rotate2(p,rim*0.42)*(1.0-rim*0.18));
    return mix(c,prev,smoothstep(-0.10,0.10,edge))+rim*sqrt(palette(0.24+0.23*sin(r*5.0)))*0.45;
}

@fragment
fn fs_main(v:Vertex)->@location(0) vec4f{
    let size=max(1.0,min(g.screen.x,g.screen.y));
    let original=v.xy*g.screen.xy/size;
    let t=g.distortion.z;
    let dt=g.distortion.w;
    let tick=floor(t*19.0);
    let amt=g.distortion.x;
    let mode=i32(g.distortion.y);
    let changing=g.transition.z>0.0 && g.transition.y<1.0;
    let valid=g.transition.z>0.0 && !changing;
    var p=original;
    if g.trace.y>0.001 {
        let radius=length(g.screen.xy)/size;
        let r=length(p);
        let distance=r-(radius+0.27)*pow(g.trace.z,0.78);
        let ring=sin(distance*24.0)*exp(-distance*distance*39.0);
        p+=p/max(0.001,r)*ring*0.16*g.trace.y*(1.0-smoothstep(0.48,1.0,g.trace.z));
    }
    if amt>0.001 { p=warp(p,tick,mode,amt); }
    var c=process(p,size);
    if g.lens.z>11.5 && g.lens.y>0.0 { c=ghosts(p,c); }
    if amt>0.001 {
        switch mode {
            case 1:{
                let d=amt*(0.021+0.048*length(p))*vec2f(cos(tick*0.7),sin(tick*0.7));
                c=vec3f(process(p+d,size).r,c.g,process(p-d,size).b);
            }
            case 2:{
                let salt=hash_cell(floor(v.position.xy)+tick);
                let lines=sin(v.position.y*2.94);
                let static_noise=vec3f(max(0.0,salt.x-0.53)*0.35);
                c=mix(c,mix(c,vec3f(luma(c)),0.6)*(0.78+0.19*lines)+static_noise,min(amt,1.0));
            }
            case 3:{
                if valid {
                    let id=floor(p*vec2f(14.0,20.0));
                    let rand=hash_cell(id+floor(t*4.0));
                    let block=step(0.27,rand.x);
                    let old=past(p+(rand-0.5)*min(0.1,dt*1.47)*amt);
                    c=mix(c,old,min(0.985,amt*1.4)*block);
                }
            }
            default: {}
        }
    }
    if valid && g.trace.x>0.001 {
        // Peak hold with exponential, frame-rate independent decay. Never add
        // a bright frame into itself and never carry a static quantization tail.
        let trail=g.trace.x;
        let q=rotate2(original,dt*(0.07+0.27*trail)) * exp(-dt*(0.16+0.30*trail));
        let decay=exp(-dt/(0.016+0.89*trail*trail));
        let old=max(vec3f(0.0),past(q)*decay-vec3f(0.002));
        c=max(c,old*min(1.0,trail*6.0));
    }
    if changing { c=scene_change(original,c); }
    return vec4f(clamp(c,vec3f(0.0),vec3f(1.0)),1.0);
}
