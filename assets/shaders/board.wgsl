// Bevy forward vertex output, location 0 is homogeneous world position.
@fragment
fn fragment(@location(0) world: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = world.xz * 4.0;
    let dist = abs(fract(uv + 0.5) - 0.5) / max(fwidth(uv), vec2(0.0001));
    let line = 1.0 - smoothstep(0.0, 1.15, min(dist.x, dist.y));
    let dot_mask = 1.0 - smoothstep(0.45, 1.8, length(dist));
    let fade = (1.0 - smoothstep(4.0, 12.0, length(world.xz))) *
        (1.0 - smoothstep(0.15, 0.65, length(fwidth(uv))));
    let color = vec3(0.009, 0.011, 0.014) + fade *
        (vec3(0.014, 0.018, 0.023) * line + vec3(0.016, 0.023, 0.030) * dot_mask);
    return vec4(color, 0.15 + fade * (0.50 * line + 0.25 * dot_mask));
}
