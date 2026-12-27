@fragment
fn fs_main(v:Vertex) -> @location(0) vec4f {
    let size = max(1.0, min(g.screen.x,g.screen.y));
    let xy = v.xy * g.screen.xy / size;
    let px = 2.0 / size;
    let ray = normalize(g.forward.xyz * g.observer.w + g.right.xyz * xy.x - g.up.xyz * xy.y);
    // Keep the more distant clouds behind both layers of rising sparks.
    let sky = rotate2(xy, g.eye.z * 0.12) + vec2f(g.forward.x, -g.forward.y) * 0.21;
    let bg = backdrop(sky, px) + embers(ray, px);
    let skin = liquid(ray, px, bg);
    return vec4f(mix(bg, skin.rgb, skin.a) * g.lens.x, 1.0);
}
