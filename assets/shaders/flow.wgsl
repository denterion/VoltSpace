// Display markers. Their velocity has no physical units.
// Bevy 0.20 MATERIAL_BIND_GROUP_INDEX for MeshMaterial3d.
@group(3) @binding(0) var<uniform> tint: vec4<f32>;
@fragment
fn fragment(@location(1) normal: vec3<f32>) -> @location(0) vec4<f32> {
    let light = dot(normalize(normal), normalize(vec3<f32>(0.35, 1.0, 0.6)));
    let color = mix(tint.rgb * 0.58, tint.rgb, light * 0.5 + 0.5);
    return vec4<f32>(color + vec3<f32>(0.26 * pow(max(light, 0.0), 8.0)), 1.0);
}
