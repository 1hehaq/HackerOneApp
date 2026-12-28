//! Native WGSL halftone dither background.

use rune::{Color, El, ElementShader, ShaderSpec, el};

const DITHER_WGSL: &str = r#"
@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let cr = rune_param(0u);
    let cg = rune_param(1u);
    let cb = rune_param(2u);
    let intensity = clamp(rune_param(4u), 0.0, 1.0);
    let fade = clamp(rune_param(5u), 0.0, 1.0);
    let cell = max(rune_param(6u), 1.0);
    let p = in.uv * u_rune.size / cell;
    let cell_id = floor(p);
    let f = fract(p) - vec2<f32>(0.5, 0.5);
    let dist = length(f);
    let grad = clamp(1.0 - (in.uv.x * 0.55 + in.uv.y * 0.45), 0.0, 1.0);
    let jitter = fract(sin(dot(cell_id, vec2<f32>(12.9898, 78.233))) * 43758.5453);
    let radius = mix(0.06, 0.38, grad) * (0.88 + 0.24 * jitter);
    let dot = 1.0 - smoothstep(radius - 0.12, radius, dist);
    let edge_dist = max(abs(in.uv.x - 0.5), abs(in.uv.y - 0.5)) * 2.0;
    let edge = 1.0 - fade * smoothstep(0.58, 1.0, edge_dist);
    let a = clamp(dot * intensity * edge, 0.0, 1.0);
    return rune_from_srgb(vec4<f32>(cr, cg, cb, a));
}
"#;

pub fn background(intensity: f32, fade: f32, color: Color) -> El {
    let shader = ElementShader::new(ShaderSpec::new(DITHER_WGSL))
        .uniform_color(color)
        .uniform_f32(intensity)
        .uniform_f32(fade)
        .uniform_f32(4.0);
    el()
        .key("dither-bg")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .shader(shader)
        .a11y_hidden()
}
