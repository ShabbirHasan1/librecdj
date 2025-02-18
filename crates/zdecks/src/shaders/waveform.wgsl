@group(0) @binding(0)
var<uniform> low: array<vec4<f32>, 1024>;
@group(0) @binding(1)
var<uniform> mid: array<vec4<f32>, 1024>;
@group(0) @binding(2)
var<uniform> high: array<vec4<f32>, 1024>;

@fragment
fn fs_main(@location(0) coord: vec2<f32>) -> @location(0) vec4<f32> {
    let index: u32 = u32(round((coord.x + 1.0) * 512.0));

    let y = (coord.y + 1.0) / 2.0;

    if high[index].r > y {
        return vec4<f32>(0., 0., 1., 1.);
    }
    if mid[index].r > y {
        return vec4<f32>(0., 1., 0., 1.);
    }
    if low[index].r > y {
        return vec4<f32>(1., 0., 0., 1.);
    }

    return vec4<f32>(0.0);
}

