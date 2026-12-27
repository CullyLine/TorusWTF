// One closed jewel per instance, with a raised keel, sloped faces and a
// narrow cut girdle. Eight axial spans x twelve sides x six vertices.
struct PetalVertex {
    @builtin(position) position: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) uv: vec2f,
    @location(3) @interpolate(flat) tint: vec3f,
};

@vertex
fn petal_vs(@builtin(vertex_index) index: u32, @builtin(instance_index) instance: u32) -> PetalVertex {
    let id = instance % 24u;
    let layer = id / 8u;
    let pose = g.petals[id];
    let cell = index / 6u;
    let corner = array<vec2u, 6>(vec2u(0,0), vec2u(1,0), vec2u(1,1),
                                  vec2u(0,0), vec2u(1,1), vec2u(0,1))[index % 6u];
    let side = (cell % 12u + corner.y) % 12u;
    let row = cell / 12u + corner.x;
    // Longitudinal position, half breadth and height. The two tips close on
    // the centreline. The widest facet is centred on the inset stone.
    let section = array<vec3f, 9>(
        vec3f(0.000, 0.000, 0.000), vec3f(0.104, 0.226, 0.234),
        vec3f(0.239, 0.436, 0.448), vec3f(0.406, 0.751, 0.799),
        vec3f(0.556, 1.000, 1.000), vec3f(0.684, 0.930, 0.863),
        vec3f(0.788, 0.742, 0.625), vec3f(0.918, 0.304, 0.243),
        vec3f(1.000, 0.000, 0.000))[row];
    let face = array<vec2f, 12>(
        vec2f(0.,1.), vec2f(0.38,0.74), vec2f(0.89,0.33),
        vec2f(1.,0.), vec2f(0.89,-0.33), vec2f(0.38,-0.67),
        vec2f(0.,-0.82), vec2f(-0.38,-0.67), vec2f(-0.89,-0.33),
        vec2f(-1.,0.), vec2f(-0.89,0.33), vec2f(-0.38,0.74))[side];
    let growth = crown_growth(layer);
    let span = array<f32, 3>(0.31, 0.45, 0.48)[layer] * (0.38 + 0.62 * growth);
    let halfWidth = array<f32, 3>(0.075, 0.123, 0.144)[layer] * growth;
    let radial = vec3f(cos(pose.x), sin(pose.x), 0.);
    let lateral = vec3f(-radial.y,radial.x,0.);
    let up = vec3f(0.,0.,1.);
    let base = crown_center(layer, instance / 24u) + radial * hinge_radius(layer);

    // Integrate the tangent along a circular arc. The sinc expansion has
    // no singularity when the hinge straightens and preserves petal length.
    let u = section.x;
    let halfTurn = 0.5 * pose.z * u;
    let midAngle = pose.y + halfTurn;
    let angle = midAngle + halfTurn;
    let arc = span * u * (1. - halfTurn * halfTurn / 6.);
    let axis = base + arc * (cos(midAngle) * radial + sin(midAngle) * up);
    let tangent = cos(angle) * radial + sin(angle) * up;
    let top = cos(angle) * up - sin(angle) * radial;
    let twist = (u - 0.28) * (0.19 + 0.075 * pose.w) * sin(pose.x * 4. + crown_drive(layer).w * 0.56);
    let across = cos(twist) * lateral + sin(twist) * top;
    let above = cos(twist) * top - sin(twist) * lateral;
    let world = axis + halfWidth * (face.x * section.y * across + 0.42 * face.y * section.z * above);
    let soft = normalize(face.x * 0.58 * across + face.y * above + (u - 0.53) * 0.66 * tangent);
    let tint = vec3f(f32(layer), f32(id % 8u), pose.w);
    return PetalVertex(project(world), world, soft, vec2f(u, face.x), tint);
}

// Analytic ink coverage. Keep the integrated energy of a fine inlay when
// it shrinks to a fraction of a pixel in the far crown.
fn petal_wire(d: f32, width: f32) -> f32 {
    let w = max(width, 0.56 * fwidth(d));
    let r = d / w;
    return (width / w) / ((1. + r * r) * (1. + r * r));
}

@fragment
fn petal_fs(p: PetalVertex) -> @location(0) vec4f {
    let u = p.uv.x;
    let y = p.uv.y;
    let a = abs(y);
    let layer = p.tint.x;
    let energy = p.tint.z;
    let drive = crown_drive(u32(layer));
    let t = drive.w;
    let phase = t * 0.68 + 1.81 * layer + 0.78539816 * p.tint.y;
    let view = normalize(g.observer.xyz - p.world);
    // Combine the physical face plane with the local curvature. The face
    // direction is reconstructed after projection for both sides of a blade.
    let plane = normalize(cross(dpdx(p.world), dpdy(p.world)));
    let flatN = select(-plane, plane, dot(plane, p.normal) >= 0.);
    let n = normalize(flatN + p.normal * 0.44);
    let normal = select(-n, n, dot(n,view) >= 0.);
    let reflected = reflect(-view, normal);
    let key = normalize(vec3f(0.68 * cos(t * 0.35), 0.79, 0.56));
    let fill = normalize(vec3f(-0.75, -0.52, -0.43));
    let diffuse = 0.24 + 0.68 * max(0., dot(normal,key)) + 0.47 * max(0., dot(normal,fill));
    let fresnel = pow(1. - clamp(dot(view, normal),0.,1.), 3.);
    let gleam = pow(max(0., dot(reflected, key)), 38.)
              + 0.65 * pow(max(0., dot(reflected, fill)), 64.);

    // Iridescent glass between the dark bevels and polished wire.
    let hue = 1. - layer * 0.5;
    let glass = palette(hue);
    let accent = palette(0.5 + 0.49 * cos(phase * 0.57 + 2.2 * u + 1.8 * reflected.x));
    let ice = mix(glass, vec3f(1.), 0.46);
    let enamel = mix(glass, accent, 0.11 + 0.38 * u + 0.24 * fresnel);
    let band = 0.5 + 0.5 * cos(10. * reflected.y + 4.2 * reflected.z + phase);
    let bevel = smoothstep(0.86, 0.94, a);
    var color = enamel * ((0.046 + 0.34 * diffuse * diffuse + 0.095 * energy)
                          * (0.68 + 0.64 * band) * (1. - 0.54 * bevel));
    color += ice * (0.78 * gleam + 0.114 * fresnel);

    // Two drifting, refracted arcs inside the material. These follow the
    // fragment's view direction as the camera slips through a hinge.
    let q = vec2f(u * 8.8, y * 2.9) + 0.9 * reflected.xy;
    let caustic = sin(q.x + sin(q.y + phase)) + 0.86 * sin(q.x * 0.59 - q.y + phase * 0.62);
    let refracted = 1. / (1. + 33. * caustic * caustic);
    color += accent * (0.13 + 0.089 * energy) * refracted;
    let border = petal_wire(a - 0.904, 0.026) + 0.51 * petal_wire(a - 0.799, 0.011);
    let spine = petal_wire(y, 0.024) + 0.36 * petal_wire(a - 0.106, 0.012);
    let arch = 0.15 + 0.53 * sin(3.14159265 * u);
    let vein = petal_wire(a - arch, 0.019) + 0.46 * petal_wire(a - arch + 0.074, 0.013);
    let ribs = (u - a * (0.15 + 0.065 * u) + 0.021 * sin(a * 5.7)) * 8.;
    let thread = petal_wire(sin(ribs * 3.14159265), 0.095) * smoothstep(0.13, 0.25, a)
               * (1. - smoothstep(0.67, 0.81, a));
    let race = 0.5 + 0.5 * cos(10. * u - 3. * phase - t * 0.7 - drive.z * 6.28);
    let tracer = pow(race, 8.) * (0.32 + 0.49 * energy);
    color += ice * (0.23 + tracer + 0.15 * g.tuning.z) * (border + 0.68 * spine);
    color += mix(accent, ice, 0.34) * ((0.36 + tracer) * vein + 0.15 * thread);

    // Rose-cut stone with an inset key line, different facets on each side.
    let x = (u - 0.556) * 3.14;
    let diamond = abs(x) + 0.91 * a;
    let lip = 0.38 + 0.046 * energy;
    let inset = 1. - smoothstep(lip - 0.025, lip + 0.025, diamond);
    let prism = clamp(0.42 + 0.20 * sign(x) - 0.17 * sign(y) + 0.19 * reflected.x, 0., 1.);
    let jewel = mix(accent, palette(1. - hue), prism) * (0.16 + 0.56 * prism + 0.14 * tracer);
    color = mix(color, jewel, inset);
    color += ice * (0.42 * petal_wire(diamond - lip, 0.023)
                   + 0.16 * petal_wire(diamond - lip - 0.079, 0.012)
                   + (0.32 + 0.55 * drive.y) * petal_wire(diamond, 0.085));
    // A pearl edge follows the selected blade while editing its route.
    if g.framing.z == 1.0 + layer*8.0 + p.tint.y {
        color += vec3f(0.46,1.0,0.86) * (0.34 + border*1.45 + spine*0.50);
    }
    let gain = (0.44 + 0.56 * drive.x) * (1. + 0.21 * drive.y);
    return vec4f(crystal_tone(color * gain, p.world), min(1., drive.x * 1.86));
}
