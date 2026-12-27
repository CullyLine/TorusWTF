// All lenses read the same full-resolution stage. The unprocessed path costs
// one tap even with a style selected, so zero is a true dry signal.
@group(0) @binding(1) var image:texture_2d<f32>;
@group(0) @binding(2) var filtering:sampler;
fn tap(p:vec2f)->vec3f {
    let uv=p*min(g.screen.x,g.screen.y)/g.screen.xy*0.5+0.5;
    let wrapped=1.0-abs(1.0-fract(uv*0.5)*2.0);
    return textureSampleLevel(image,filtering,wrapped,0.0).rgb;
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
@fragment
fn fs_main(v:Vertex)->@location(0) vec4f{
    let size=max(1.0,min(g.screen.x,g.screen.y));
    let p=v.xy*g.screen.xy/size;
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
    return vec4f(clamp(color,vec3f(0.0),vec3f(1.0)),1.0);
}
