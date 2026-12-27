// Two closed rails, sixteen cut stones and up to 192 spectrum needles.
// Each crown uses 2 * 144 * 8 * 6 + 16 * 8 * 3 * 6 + 192 * 24 vertices.
const ORR_TAU: f32 = 6.28318530718;
const ORR_Z = vec3f(0.0, 0.0, 1.0);

struct OrrVertex {
    @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) uv: vec2f,
    @location(3) @interpolate(flat) material: u32,
    @location(4) @interpolate(flat) tint: vec3f,
    @location(5) level: f32,
    @location(6) @interpolate(flat) drive: vec4f,
};

struct OrrFrame {
    center: vec3f,
    radial: vec3f,
    tangent: vec3f,
    axis: vec3f,
    width: f32,
};

// The smaller outer wires weave through the space behind their petals.
// Use the analytic tangent so their cross sections follow the axial weave.
fn orr_frame(layer: u32, wire: bool, turn: f32, center: vec3f) -> OrrFrame {
    let l = f32(layer);
    let drive = crown_drive(layer);
    let t = drive.w;
    let a = turn * ORR_TAU;
    var spin = g.petals[layer * 8u].x;
    var r = hinge_radius(layer);
    var z = 0.0;
    var dr = 0.0;
    var dz = 0.0;
    var w = 0.009 + l * 0.002;
    if wire {
        if layer == 2u {
            spin = 0.068 * t;
            r = 1.09 + 0.021 * drive.y;
            z = -0.028 + 0.019 * sin(8.0 * a + t * 0.32);
            dz = 0.152 * cos(8.0 * a + t * 0.32);
            w = 0.009;
        } else {
            let ripple = 8.0 * a;
            let amp = (0.029 + l * 0.029) * (1.0 + 0.24 * drive.y);
            r = 0.229 + l * 0.217 - amp * cos(ripple);
            z = -0.067 - l * 0.024 + 0.021 * sin(ripple);
            dr = 8.0 * amp * sin(ripple);
            dz = 0.168 * cos(ripple);
            w = 0.0039 + l * 0.001;
        }
    }
    let dir = vec3f(cos(a + spin), sin(a + spin), 0.0);
    let along = normalize(cross(ORR_Z, dir) * r + dir * dr + ORR_Z * dz);
    let radial = normalize(cross(along, ORR_Z));
    return OrrFrame(center + dir * r + ORR_Z * z, radial, along, cross(radial, along), w);
}

@vertex
fn orrery_vs(@builtin(vertex_index) index: u32, @builtin(instance_index) instance: u32) -> OrrVertex {
    let layer = instance % 3u;
    let drive = crown_drive(layer);
    let growth = crown_growth(layer);
    let center = crown_center(layer, instance / 3u);
    let base = palette(1.0 - 0.5 * f32(layer));
    let k = index % 6u;
    let u = array<u32, 6>(0u, 1u, 0u, 0u, 1u, 1u)[k];
    let v = array<u32, 6>(0u, 0u, 1u, 1u, 0u, 1u)[k];
    if index < 13824u {
        let quad = index / 6u;
        let wire = quad >= 1152u;
        let turn = f32((quad / 8u) % 144u + u) / 144.0;
        let hoop = orr_frame(layer, wire, turn, center);
        let cross_turn = (f32(quad % 8u + v) + 0.5) * 0.125;
        let theta = ORR_TAU * cross_turn;
        let normal = cos(theta) * hoop.radial + sin(theta) * hoop.axis;
        let world = hoop.center + hoop.width * growth * normal;
        let level = g.petals[layer * 8u + ((quad / 144u) % 8u)].w;
        return OrrVertex(project(world), world, normal, vec2f(turn, cross_turn), select(0u, 1u, wire), base, level, drive);
    }
    if index < 16128u {
        let quad = (index - 13824u) / 6u;
        let stone = quad / 24u;
        let wire = stone >= 8u;
        let sector = stone % 8u;
        let hoop = orr_frame(layer, wire, (f32(sector) + 0.5) * 0.125, center);
        let level = g.petals[layer * 8u + sector].w;
        let size = (0.012 + 0.006 * f32(layer)) * select(1.0, 1.3, wire) * (1.0 + 0.09 * drive.y) * growth;
        let band = (quad / 8u) % 3u;
        let side = f32(quad % 8u);
        let angle = (side + f32(u)) * 0.125 * ORR_TAU;
        let facet = (side + 0.5) * 0.125 * ORR_TAU;
        let profile = array<vec2f, 4>(vec2f(0.0, -1.04), vec2f(1.0, 0.08),
                                      vec2f(0.56, 0.81), vec2f(0.0, 0.95))[band + v];
        let direction = hoop.radial * cos(angle) + hoop.tangent * sin(angle) * 1.54;
        let world = hoop.center + size * (direction * profile.x + hoop.axis * profile.y);
        let slope = array<f32, 3>(-0.89, 0.60, 4.0)[band];
        let normal = hoop.radial * cos(facet) + hoop.tangent * sin(facet) / 1.54 + hoop.axis * slope;
        let tint = mix(base, palette(0.5 + 0.5 * sin(f32(sector) * 2.31 + 0.24 * drive.w)), 0.4);
        return OrrVertex(project(world), world, normal, vec2f(f32(u), profile.x), 2u, tint, level, drive);
    }

    // Sixteen mirrored fans follow the selected source. On the inner wires
    // the same solid, shortened, forms a string of graduated seed pearls.
    let n = (index - 16128u) / 24u;
    let count = array<u32, 3>(48u, 96u, 192u)[layer];
    if n >= count {
        return OrrVertex(vec4f(2.0,2.0,2.0,1.0), center, ORR_Z, vec2f(0.0), 3u, base, 0.0, drive);
    }
    let turn = (f32(n) + 0.5) / f32(count);
    let hoop = orr_frame(layer, true, turn, center);
    let fan = abs(fract(turn * 8.0) - 0.5) * 2.0;
    let wave = 0.5 + 0.5 * cos(8. * fan + 3.2 * drive.w + 0.5 * sin(19. * fan));
    let level = min(1.5, (0.41 + 0.91 * wave) * drive.y);
    let needle = layer == 2u;
    let extent = select(0.011 + 0.007 * level, 0.022 + 0.015 * cos(fan * 6.28)
        + (0.051 + 0.036 * drive.y) * level, needle) * growth;
    let width = select(0.0041, 0.0037 + 0.0013 * level, needle) * growth;
    let offset = select(0.0, 0.008, needle);
    let side = f32((index / 6u) % 4u);
    let cap = k >= 3u;
    let pole = k == 0u || k == 5u;
    let angle = (side + f32(u)) * ORR_TAU * 0.25;
    let f = (side + 0.5) * ORR_TAU * 0.25;
    let height = select(0.71, select(0.0, 1.0, cap), pole);
    let lateral = hoop.tangent * cos(angle) + hoop.axis * sin(angle);
    let world = hoop.center + hoop.radial * (offset + extent * height) + lateral * select(width, 0.0, pole);
    let normal = hoop.tangent * cos(f) + hoop.axis * sin(f)
        + hoop.radial * width / (extent * select(-0.71, 0.29, cap));
    return OrrVertex(project(world), world, normal, vec2f(fan, height), 3u, mix(base, palette(fan), 0.44), level, drive);
}

fn orr_line(d: f32, half_width: f32, pixel: f32) -> f32 {
    let w = max(half_width, pixel);
    return (half_width / w) * (1.0 - smoothstep(0.4 * w, 1.5 * w, abs(d)));
}

@fragment
fn orrery_fs(s: OrrVertex) -> @location(0) vec4f {
    let n = normalize(s.normal);
    let view = normalize(g.observer.xyz - s.world);
    let reflection = reflect(-view, n);
    let fresnel = pow(1.0 - min(1.0, abs(dot(n, view))), 3.0);
    let key = max(dot(n, vec3f(-0.48, 0.64, 0.60)), 0.0);
    let light_strip = pow(1.0 - 0.67 * abs(reflection.y - 0.31), 11.0)
                    + pow(1.0 - 0.61 * abs(reflection.x + 0.58), 16.0);
    let bronze = vec3f(1.0,0.62,0.28);
    let glint = mix(vec3f(1.0,0.92,0.73), s.tint, 0.32);
    let metal = bronze * (0.043 + 0.097 * key) + glint * (0.068 * fresnel + 0.41 * light_strip);
    let glow = 0.57 + 0.59 * g.tuning.z;
    let t = s.drive.w;
    let footprint = max(vec2f(0.00001), fwidth(s.uv));
    var color = metal;
    if s.material < 2u {
        // Opposed channels of enamel with gold lips, diamond engravings
        // and an indexed light that travels from stone to stone.
        let face = abs(fract(s.uv.y * 2.0) - 0.5);
        let width = footprint.y * 2.0;
        let engraving = abs(fract(s.uv.x * 64.0 + 0.5) - 0.5);
        let stroke = orr_line(face + 0.43 * engraving - 0.19, 0.022, width + 27.52 * footprint.x);
        let border = orr_line(face - 0.22, 0.04, width);
        let pulse = 0.5 + 0.5 * cos(s.uv.x * ORR_TAU * 8.0 - t * 2.1 - 4.8 * s.drive.z);
        let led = orr_line(face, 0.043, width) * (0.42 + s.level * 0.37 + pow(pulse, 7.0) * 0.53);
        let lacquer = s.tint * (0.086 + 0.098 * key + glow * led) + glint * (0.078 * light_strip + 0.19 * stroke);
        let enamel = 1.0 - smoothstep(0.22 - width, 0.22 + width, face);
        color = mix(metal, lacquer, enamel) + bronze * 0.25 * border;
    } else if s.material == 2u {
        let bezel = orr_line(s.uv.y - 0.93, 0.088, footprint.y);
        let cleave = orr_line(s.uv.x - 0.5, 0.037, footprint.x);
        let flash = max(0.0, dot(reflection, vec3f(0.6,0.0,0.8)));
        color = s.tint * (0.19 + 0.49 * key + 0.21 * s.level + 0.22 * fresnel);
        color += glint * (0.1 * cleave + 0.34 * light_strip + 0.9 * pow(flash, 11.0));
        color = mix(color, metal + bronze * 0.15, bezel);
    } else {
        let tip = smoothstep(0.60, 0.94, s.uv.y);
        color = mix(metal, s.tint * (0.17 + 0.31 * s.level), 0.68)
              + glint * glow * tip * (0.32 + 0.52 * s.drive.y + 0.25 * s.level);
    }
    return vec4f(crystal_tone(color * (0.4 + 0.6 * s.drive.x), s.world), min(1., s.drive.x * 1.86));
}
