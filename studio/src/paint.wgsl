// Turn the wet field into drawn shapes. Everything outside the spill
// is the actual visualizer, including its background and fine particles.
@group(0) @binding(5) var paint:texture_2d<f32>;

fn wet_at(p:vec2f)->vec4f {
    return textureSampleLevel(paint,filtering,mirror_uv(p),0.);
}

fn paint_spill(p:vec2f,c:vec3f,px:f32,amt:f32)->vec3f {
    let t=g.screen.z;
    let pulse=g.beat.z;
    let power=max(0.,amt-1.);
    let wave=sin(13.*p.yx+2.6*sin(7.*p+p.yx*3.-t*1.8)+vec2f(t,-2.8*t));
    let curl=sin(31.*p+1.5*wave.yx+vec2f(-2.1*t,1.9*t));
    let wobble=(wave+0.26*curl)*(0.009+0.008*g.audio.y+0.007*power);
    let q=p+wobble-p*(0.017*g.audio.w);
    let e=vec2f(0.011,0.);
    let l=wet_at(q-e);
    let r=wet_at(q+e);
    let u=wet_at(q-e.yx);
    let d=wet_at(q+e.yx);
    let w=0.32*wet_at(q)+0.17*(l+r+u+d);
    let level=0.41-0.038*g.audio.x-0.043*pulse-0.057*power;
    let scale=1.71+0.46*g.beat.y;
    let drop=w.a*scale;
    let ink=max(w.r,drop);
    let grad=select(vec2f(r.r-l.r,d.r-u.r),scale*vec2f(r.a-l.a,d.a-u.a),w.r<drop);
    let slope=max(0.055,length(grad));
    let normal=grad/slope;
    let light=dot(normal,vec2f(0.52,0.85));
    let aa=clamp(slope*px/(2.*e.x),0.018,0.14);
    let line=min(slope*0.33+0.017,0.17);
    let wet=smoothstep(level-aa,level+aa,ink);
    let edge=smoothstep(level-line-aa,level-line+aa,ink);
    let shadow=wet_at(q-vec2f(0.013,0.023));
    var base=mix(c,c*vec3f(0.32,0.17,0.53),smoothstep(level-0.09,level+0.14,shadow.r));
    let outline=vec3f(0.043,0.014,0.098);

    // Broad candy colors separated by a darker lip and fine inner folds.
    let dye=w.g+0.049*wave.y+0.035*curl.x;
    let pink=vec3f(0.97,0.21,0.61);
    let mint=vec3f(0.28,0.99,0.78);
    let lilac=vec3f(0.60,0.28,0.96);
    let cool=smoothstep(0.33,0.37,dye);
    let hot=smoothstep(0.76,0.80,dye);
    var body=mix(mix(lilac,mint,cool),pink,hot);
    let shade=mix(mix(vec3f(0.25,0.055,0.57),vec3f(0.027,0.59,0.61),cool),vec3f(0.69,0.049,0.45),hot);
    let spray=smoothstep(w.r,w.r+0.07,drop);
    let lip=ink-level+0.10*light;
    let core=smoothstep(0.085-aa,0.085+aa,lip);
    let bead=mix(vec3f(0.93,0.29,0.21),vec3f(1.,0.87,0.35),core);
    // Fold a second ribbon over the fresh imprint. Reveal the lit
    // structure underneath where the paint thins out on top of a ridge.
    let tint_grad=vec2f(r.g-l.g,d.g-u.g);
    let dye_edge=min(abs(dye-0.35),abs(dye-0.78));
    let seam=1.-smoothstep(0.012,0.052,dye_edge);
    let fold=w.b-0.50+0.073*wave.y+0.039*curl.x;
    let fold_grad=vec2f(r.b-l.b,d.b-u.b);
    let taper=smoothstep(-0.1,0.44,wave.x+fold_grad.y);
    let mark=(1.-smoothstep(0.003,0.011+0.18*length(fold_grad),abs(fold)))*taper;
    let relief=smoothstep(0.18,0.58,w.b+0.42*fold_grad.y);
    body=mix(shade,body,core*(0.54+0.46*relief));
    body=mix(body,shade,seam*0.66);
    body=mix(body,outline,max(mark*0.92,seam*0.64*smoothstep(0.02,0.11,tint_grad.y)));
    let raw=tap(q);
    let glint=smoothstep(0.54,0.75,max(raw.r,max(raw.g,raw.b)));
    body=mix(body,raw,0.065+0.26*glint+0.12*smoothstep(0.01,0.085,fold));
    body=mix(body,bead,spray);
    let rim=1.-smoothstep(0.022,0.046+aa,abs(ink-level-0.157));
    let brush=(1.-smoothstep(0.006,0.025,abs(fold-0.071)))*
              smoothstep(0.025,0.11,dot(fold_grad,vec2f(0.55,0.85)));
    let shine=max(rim*smoothstep(0.54,0.91,light),brush*(1.-spray))*(0.75+0.17*g.audio.z);
    body=mix(body,vec3f(0.98,1.,0.87),min(1.,shine));
    let painted=mix(outline,body,wet);
    return mix(base,painted*min(1.1,g.lens.x*1.16),edge);
}
