// A flat color that pulses with twin.time; twin.user.x picks the hue.

@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let t = 0.5 + 0.5 * sin(twin.time + twin.user.x);
    return vec4<f32>(pos.x / twin.resolution.x, t, 0.6, 1.0);
}
