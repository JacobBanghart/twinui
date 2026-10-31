// twinui canvas prelude: prepended to every Canvas shader.
//
// twin.resolution  the canvas size in physical pixels
// twin.time        seconds since the canvas was attached
// twin.user        the four floats the screen's `uniforms:` method returns
struct Twin {
    resolution: vec2<f32>,
    time: f32,
    pad: f32,
    user: vec4<f32>,
}

@group(0) @binding(0) var<uniform> twin: Twin;

// One triangle that covers the canvas; the shader's fs_main colors every pixel.
@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let uv = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0);
}

