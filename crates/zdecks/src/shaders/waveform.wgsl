
struct Uniforms {
    low:  array<f32, 1024>,
    mid:  array<f32, 1024>,
    high: array<f32, 1024>,
};

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

@fragment
fn fs_main(@location(0) coord: vec2<f32>) -> @location(0) vec4<f32> {
    let index = round(coord.x * 1024.0);

    if uniforms.high[index] > coord.y {
        return vec4<f32>(0., 0., 1., 1.);
    }
    if uniforms.mid[index] > coord.y {
        return vec4<f32>(0., 1., 0., 1.);
    }
    if uniforms.low[index] > coord.y {
        return vec4<f32>(1., 0., 0., 1.);
    }

    return vec4<f32>(0.0);
}

