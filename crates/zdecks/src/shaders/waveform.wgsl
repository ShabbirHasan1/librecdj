@group(0) @binding(0)
var<storage, read> waveform: array<vec4<f32>>;

@fragment
fn fs_main(@location(0) coord: vec2<f32>) -> @location(0) vec4<f32> {
    let index: u32 = u32(round((coord.x + 1.0) * 512.0));

    let y = (coord.y + 1.0) / 2.0;

    if waveform[index].r > y {
        return vec4<f32>(0., 0., 1., 1.);
    }
    if waveform[index].g > y {
        return vec4<f32>(0., 1., 0., 1.);
    }
    if waveform[index].b > y {
        return vec4<f32>(1., 0., 0., 1.);
    }

    return vec4<f32>(0.0);
}

