@group(0) @binding(1) var image:texture_2d<f32>;
@group(0) @binding(2) var filtering:sampler;

@fragment
fn fs_main(v:Vertex)->@location(0) vec4f {
    return textureSampleLevel(image, filtering, v.xy*0.5+0.5, 0.0);
}
