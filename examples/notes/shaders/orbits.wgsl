// One glowing body per note, each on its own ring around a small sun.
// twin.user.x: the number of notes; twin.user.y: 1 when paused.

fn hue(t: f32) -> vec3<f32> {
    return 0.5 + 0.5 * cos(6.28318 * (vec3<f32>(0.0, 0.33, 0.67) + t));
}

@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let res = twin.resolution;
    let uv = (pos.xy - 0.5 * res) / res.y;
    let r = length(uv);
    let count = min(i32(twin.user.x), 24);
    let t = select(twin.time, 0.0, twin.user.y > 0.5);

    var color = mix(vec3<f32>(0.03, 0.04, 0.10), vec3<f32>(0.09, 0.05, 0.16), clamp(r * 1.6, 0.0, 1.0));
    color += vec3<f32>(1.0, 0.72, 0.30) * clamp(0.012 / max(r * r, 0.0004), 0.0, 1.5);

    for (var i = 0; i < count; i++) {
        let fi = f32(i);
        let radius = 0.07 + 0.38 * (fi + 1.0) / f32(count);
        let ring = 1.0 - smoothstep(0.0, 0.004, abs(r - radius));
        color += vec3<f32>(0.25, 0.30, 0.55) * ring * 0.35;
        let angle = t * (1.1 / (0.6 + fi * 0.25)) + fi * 2.399;
        let body = vec2<f32>(cos(angle), sin(angle)) * radius;
        let d = length(uv - body);
        color += hue(fi * 0.13) * clamp(0.00045 / (d * d + 0.00002), 0.0, 2.0);
    }
    return vec4<f32>(color, 1.0);
}
