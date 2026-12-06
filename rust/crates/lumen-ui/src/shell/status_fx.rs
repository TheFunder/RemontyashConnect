//! Signature RemontyashConnect visual identity:
//! 1. **GLSL Spotify-Wrapped Concentric Wave + 1:1 Film Grain Shader** (`egui_glow`):
//!    - Deep matte charcoal center (`#131416`) for effortless readability.
//!    - Organic sinusoidal concentric color waves along the edges, smoothly
//!      transitioning across statuses (`Idle`, `Connecting`, `Connected`, `Error`)
//!      and selectable user presets.
//!    - High-frequency monochrome film grain computed directly in GLSL from
//!      `gl_FragCoord.xy` (`1px = 1px`, strength `0.105`, zero blur).
//! 2. **Metro-Door Inward Perimeter Glow**:
//!    - `Idle`: off (`opacity = 0`).
//!    - `Connecting`: 2 smooth chasing amber (`#FFB800`) inward light pulses.
//!    - `Connected` (strictly after real VPN connection or active `winws2.exe`):
//!      clean, steady emerald (`#10B981`) inward perimeter glow.
//!    - `Error`: 4-second bottom-to-top soft crimson lightbox sweep that fades out.
//! 3. **Localized Inline Title-Bar Status** (via `lumen_core::i18n::tr`).

use std::sync::Arc;
use std::time::Duration;

use eframe::egui_glow::{self, glow};
use egui::{
    Color32, Context, FontId, Id, LayerId, Mesh, Order, PaintCallback, Painter, Pos2, Rect, Shape,
    pos2,
};
use egui::epaint::Vertex;
use lumen_core::i18n::tr;
use parking_lot::Mutex;

use super::theme::{Theme, semibold};

/// 7 selectable background wave gradient presets in Settings.
pub(crate) const GRADIENT_PRESETS: &[(&str, &str)] = &[
    ("wrapped", "Spotify Wrapped"),
    ("graphite", "Graphite Core"),
    ("matrix", "Kernel Matrix"),
    ("bios", "BIOS Midnight"),
    ("thermal", "Thermal Throttling"),
    ("cyberdeck", "Cyberdeck CRT"),
    ("silicon", "Silicon Frost"),
];

pub(crate) fn normalize_gradient_preset(raw: &str) -> &'static str {
    for &(id, _) in GRADIENT_PRESETS {
        if raw.eq_ignore_ascii_case(id) {
            return id;
        }
    }
    "wrapped"
}

/// High-level visual status driving the GLSL wave colors, perimeter glow & title.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum StatusMode {
    #[default]
    Idle,
    Connecting,
    Connected,
    Error,
}

const EVENT_DURATION: f64 = 4.0;
const RISE_DURATION: f64 = 0.45;
const FADE_OUT_START: f64 = 3.05;

const VERT_SRC: &str = r#"#version 330 core
layout(location = 0) in vec2 a_pos;
void main() {
    gl_Position = vec4(a_pos, 0.0, 1.0);
}
"#;

const FRAG_SRC: &str = r#"#version 330 core
precision highp float;

uniform vec2  u_resolution;
uniform vec2  u_logical_size;
uniform float u_time;
uniform float u_dark;
uniform float u_grain;
uniform float u_breath;
uniform float u_intensity;
uniform vec3  u_col0;
uniform vec3  u_col1;
uniform vec3  u_col2;

out vec4 frag_color;

// High-frequency monochrome hash strictly per physical pixel (gl_FragCoord.xy).
float hash12(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

float vnoise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    float a = hash12(i);
    float b = hash12(i + vec2(1.0, 0.0));
    float c = hash12(i + vec2(0.0, 1.0));
    float d = hash12(i + vec2(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

float fbm(vec2 p) {
    float v = 0.0;
    float a = 0.5;
    mat2 rot = mat2(0.80, -0.60, 0.60, 0.80);
    for (int i = 0; i < 4; i++) {
        v += a * vnoise(p);
        p = rot * p * 2.03 + vec2(13.7, 29.1);
        a *= 0.5;
    }
    return v;
}

void main() {
    vec2 uv = gl_FragCoord.xy / max(u_resolution, vec2(1.0));
    float aspect = u_resolution.x / max(u_resolution.y, 1.0);
    vec3 color;

    if (u_dark > 0.5) {
        // Organic domain-warped fBm scalar height field normalized strictly to logical 1280x800
        // (100% DPI-independent so islands look identical on every monitor & scaling).
        float t = u_time * 0.14;
        vec2 logical_pos = (uv - 0.5) * max(u_logical_size, vec2(1.0));
        vec2 p = (logical_pos / vec2(1280.0, 800.0)) * 2.25;
        vec2 q = vec2(
            fbm(p + vec2(t * 0.55, -t * 0.42)),
            fbm(p + vec2(5.2, 1.3) + vec2(-t * 0.38, t * 0.48))
        );
        vec2 r = vec2(
            fbm(p + 2.1 * q + vec2(1.7, 9.2) + t * 0.25),
            fbm(p + 2.1 * q + vec2(8.3, 2.8) - t * 0.22)
        );
        float raw = fbm(p + 1.85 * r);
        float v = clamp(raw * 1.15 * u_breath, 0.0, 1.0);

        vec3 c_bg   = vec3(0.0745, 0.0784, 0.0863); // #131416
        vec3 c_peak = mix(u_col2, vec3(0.8471, 0.9529, 0.8627), 0.55); // #D8F3DC
        vec3 c_core = mix(u_col2, vec3(0.9686, 0.6980, 0.4039), 0.72); // #F7B267

        // Cutoff v < 0.54 keeps 60-70% clean matte #131416 on all screens
        vec3 island = c_bg;
        island = mix(island, u_col0, smoothstep(0.54, 0.62, v));
        island = mix(island, u_col1, smoothstep(0.62, 0.70, v));
        island = mix(island, u_col2, smoothstep(0.70, 0.80, v));
        island = mix(island, c_peak, smoothstep(0.80, 0.90, v));
        island = mix(island, c_core, smoothstep(0.90, 1.00, v));

        color = mix(c_bg, island, u_intensity);
        float h = hash12(floor(gl_FragCoord.xy));
        color = clamp(color + vec3((h - 0.5) * u_grain), 0.0, 1.0);
    } else {
        // Light mode: vivid emerald-blue concentric Noise Gradient over cool pearl #E4EDF5
        float t = u_time * 0.42;
        vec2 warp = vec2(
            sin(uv.y * 4.2 + t) * 0.075 + cos(uv.x * 3.1 - t * 0.7) * 0.045,
            cos(uv.x * 3.8 - t * 0.85) * 0.075 + sin(uv.y * 3.4 + t * 0.6) * 0.045
        );
        vec2 wuv = uv + warp;
        vec2 c1 = vec2(0.08, 0.94);
        vec2 c2 = vec2(0.92, 0.06);
        float d1 = length((wuv - c1) * vec2(aspect * 0.78, 1.0));
        float d2 = length((wuv - c2) * vec2(aspect * 0.78, 1.0));
        float wave1 = 0.5 + 0.5 * sin(d1 * 11.5 - t * 1.4);
        float wave2 = 0.5 + 0.5 * sin(d2 * 10.5 + t * 1.2);
        float band  = mix(wave1, wave2, smoothstep(0.25, 0.75, uv.x));
        vec3 grad = mix(u_col0, u_col1, smoothstep(0.05, 0.58, band));
        grad = mix(grad, u_col2, smoothstep(0.45, 0.96, wave2 * 0.7 + (1.0 - wave1) * 0.3));
        vec2 centered = (uv - 0.5) * vec2(1.42, 1.62);
        float radial = length(centered);
        float edge_mask = smoothstep(0.24, 0.96, radial);
        float wave_envelope = edge_mask * (0.58 + 0.42 * mix(wave1, wave2, 0.5)) * u_breath;
        vec3 base = vec3(0.894, 0.929, 0.961); // #E4EDF5
        color = mix(base, grad, clamp(wave_envelope * 0.76 * u_intensity, 0.0, 0.88));
        float h = hash12(floor(gl_FragCoord.xy));
        float g_light = -(h * 0.85 + 0.15) * u_grain + 0.25 * u_grain;
        color = clamp(color + vec3(g_light), 0.0, 1.0);
    }

    frag_color = vec4(color, 1.0);
}
"#;

const VERT_SRC_130: &str = r#"#version 130
in vec2 a_pos;
void main() {
    gl_Position = vec4(a_pos, 0.0, 1.0);
}
"#;

const FRAG_SRC_130: &str = r#"#version 130
uniform vec2  u_resolution;
uniform vec2  u_logical_size;
uniform float u_time;
uniform float u_dark;
uniform float u_grain;
uniform float u_breath;
uniform float u_intensity;
uniform vec3  u_col0;
uniform vec3  u_col1;
uniform vec3  u_col2;

out vec4 frag_color;

float hash12(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

float vnoise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    float a = hash12(i);
    float b = hash12(i + vec2(1.0, 0.0));
    float c = hash12(i + vec2(0.0, 1.0));
    float d = hash12(i + vec2(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

float fbm(vec2 p) {
    float v = 0.0;
    float a = 0.5;
    mat2 rot = mat2(0.80, -0.60, 0.60, 0.80);
    for (int i = 0; i < 4; i++) {
        v += a * vnoise(p);
        p = rot * p * 2.03 + vec2(13.7, 29.1);
        a *= 0.5;
    }
    return v;
}

void main() {
    vec2 uv = gl_FragCoord.xy / max(u_resolution, vec2(1.0));
    float aspect = u_resolution.x / max(u_resolution.y, 1.0);
    vec3 color;

    if (u_dark > 0.5) {
        float t = u_time * 0.14;
        vec2 logical_pos = (uv - 0.5) * max(u_logical_size, vec2(1.0));
        vec2 p = (logical_pos / vec2(1280.0, 800.0)) * 2.25;
        vec2 q = vec2(
            fbm(p + vec2(t * 0.55, -t * 0.42)),
            fbm(p + vec2(5.2, 1.3) + vec2(-t * 0.38, t * 0.48))
        );
        vec2 r = vec2(
            fbm(p + 2.1 * q + vec2(1.7, 9.2) + t * 0.25),
            fbm(p + 2.1 * q + vec2(8.3, 2.8) - t * 0.22)
        );
        float raw = fbm(p + 1.85 * r);
        float v = clamp(raw * 1.15 * u_breath, 0.0, 1.0);

        vec3 c_bg   = vec3(0.0745, 0.0784, 0.0863);
        vec3 c_peak = mix(u_col2, vec3(0.8471, 0.9529, 0.8627), 0.55);
        vec3 c_core = mix(u_col2, vec3(0.9686, 0.6980, 0.4039), 0.72);

        vec3 island = c_bg;
        island = mix(island, u_col0, smoothstep(0.54, 0.62, v));
        island = mix(island, u_col1, smoothstep(0.62, 0.70, v));
        island = mix(island, u_col2, smoothstep(0.70, 0.80, v));
        island = mix(island, c_peak, smoothstep(0.80, 0.90, v));
        island = mix(island, c_core, smoothstep(0.90, 1.00, v));

        color = mix(c_bg, island, u_intensity);
        float h = hash12(floor(gl_FragCoord.xy));
        color = clamp(color + vec3((h - 0.5) * u_grain), 0.0, 1.0);
    } else {
        float t = u_time * 0.42;
        vec2 warp = vec2(
            sin(uv.y * 4.2 + t) * 0.075 + cos(uv.x * 3.1 - t * 0.7) * 0.045,
            cos(uv.x * 3.8 - t * 0.85) * 0.075 + sin(uv.y * 3.4 + t * 0.6) * 0.045
        );
        vec2 wuv = uv + warp;
        vec2 c1 = vec2(0.08, 0.94);
        vec2 c2 = vec2(0.92, 0.06);
        float d1 = length((wuv - c1) * vec2(aspect * 0.78, 1.0));
        float d2 = length((wuv - c2) * vec2(aspect * 0.78, 1.0));
        float wave1 = 0.5 + 0.5 * sin(d1 * 11.5 - t * 1.4);
        float wave2 = 0.5 + 0.5 * sin(d2 * 10.5 + t * 1.2);
        float band  = mix(wave1, wave2, smoothstep(0.25, 0.75, uv.x));
        vec3 grad = mix(u_col0, u_col1, smoothstep(0.05, 0.58, band));
        grad = mix(grad, u_col2, smoothstep(0.45, 0.96, wave2 * 0.7 + (1.0 - wave1) * 0.3));
        vec2 centered = (uv - 0.5) * vec2(1.42, 1.62);
        float radial = length(centered);
        float edge_mask = smoothstep(0.24, 0.96, radial);
        float wave_envelope = edge_mask * (0.58 + 0.42 * mix(wave1, wave2, 0.5)) * u_breath;
        vec3 base = vec3(0.894, 0.929, 0.961);
        color = mix(base, grad, clamp(wave_envelope * 0.76 * u_intensity, 0.0, 0.88));
        float h = hash12(floor(gl_FragCoord.xy));
        float g_light = -(h * 0.85 + 0.15) * u_grain + 0.25 * u_grain;
        color = clamp(color + vec3(g_light), 0.0, 1.0);
    }

    frag_color = vec4(color, 1.0);
}
"#;

struct WaveShaderProgram {
    program: glow::Program,
    vao: glow::VertexArray,
    _vbo: glow::Buffer,
    u_resolution: Option<glow::UniformLocation>,
    u_logical_size: Option<glow::UniformLocation>,
    u_time: Option<glow::UniformLocation>,
    u_dark: Option<glow::UniformLocation>,
    u_grain: Option<glow::UniformLocation>,
    u_breath: Option<glow::UniformLocation>,
    u_intensity: Option<glow::UniformLocation>,
    u_col0: Option<glow::UniformLocation>,
    u_col1: Option<glow::UniformLocation>,
    u_col2: Option<glow::UniformLocation>,
}

impl WaveShaderProgram {
    unsafe fn compile(gl: &glow::Context) -> Option<Self> {
        unsafe { Self::compile_pair(gl, VERT_SRC, FRAG_SRC) }
            .or_else(|| unsafe { Self::compile_pair(gl, VERT_SRC_130, FRAG_SRC_130) })
    }

    unsafe fn compile_pair(gl: &glow::Context, vert_src: &str, frag_src: &str) -> Option<Self> {
        use glow::HasContext as _;
        unsafe {
            let program = gl.create_program().ok()?;
            let vert = gl.create_shader(glow::VERTEX_SHADER).ok()?;
            gl.shader_source(vert, vert_src);
            gl.compile_shader(vert);
            if !gl.get_shader_compile_status(vert) {
                gl.delete_shader(vert);
                gl.delete_program(program);
                return None;
            }
            let frag = gl.create_shader(glow::FRAGMENT_SHADER).ok()?;
            gl.shader_source(frag, frag_src);
            gl.compile_shader(frag);
            if !gl.get_shader_compile_status(frag) {
                gl.delete_shader(vert);
                gl.delete_shader(frag);
                gl.delete_program(program);
                return None;
            }
            gl.attach_shader(program, vert);
            gl.attach_shader(program, frag);
            gl.bind_attrib_location(program, 0, "a_pos");
            gl.link_program(program);
            gl.detach_shader(program, vert);
            gl.detach_shader(program, frag);
            gl.delete_shader(vert);
            gl.delete_shader(frag);
            if !gl.get_program_link_status(program) {
                gl.delete_program(program);
                return None;
            }
            let vao = gl.create_vertex_array().ok()?;
            let vbo = gl.create_buffer().ok()?;
            let verts: [f32; 6] = [-1.0, -1.0, 3.0, -1.0, -1.0, 3.0];
            let bytes: &[u8] = std::slice::from_raw_parts(
                verts.as_ptr().cast::<u8>(),
                std::mem::size_of_val(&verts),
            );
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::STATIC_DRAW);
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 8, 0);
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            Some(Self {
                u_resolution: gl.get_uniform_location(program, "u_resolution"),
                u_logical_size: gl.get_uniform_location(program, "u_logical_size"),
                u_time: gl.get_uniform_location(program, "u_time"),
                u_dark: gl.get_uniform_location(program, "u_dark"),
                u_grain: gl.get_uniform_location(program, "u_grain"),
                u_breath: gl.get_uniform_location(program, "u_breath"),
                u_intensity: gl.get_uniform_location(program, "u_intensity"),
                u_col0: gl.get_uniform_location(program, "u_col0"),
                u_col1: gl.get_uniform_location(program, "u_col1"),
                u_col2: gl.get_uniform_location(program, "u_col2"),
                program,
                vao,
                _vbo: vbo,
            })
        }
    }
}

/// Persistent per-window state for GLSL shader handle, color transitions & timers.
#[derive(Default)]
pub(super) struct StatusFx {
    shader: Arc<Mutex<Option<WaveShaderProgram>>>,
    shader_attempted: Arc<Mutex<bool>>,
    blended_cols: Option<[[f32; 3]; 3]>,
    last_time: Option<f64>,
    last_mode: StatusMode,
    last_message: String,
    event_mode: StatusMode,
    event_started_at: Option<f64>,
    event_label: String,
    connected_fade: f32,
    connected_since: Option<f64>,
}

impl StatusFx {
    /// 3-stop normalized RGB (`0..1`) palette for Idle preset or active status,
    /// adapted to both Dark (rich neon/deep waves) and Light (airy pastel waves).
    fn target_palette(mode: StatusMode, preset: &str, dark: bool) -> [[f32; 3]; 3] {
        if !dark {
            return match mode {
                // Light Connecting: warm amber (#F59E0B) -> golden (#FBBF24) -> apricot (#FB923C)
                StatusMode::Connecting => [
                    [0.961, 0.620, 0.043], // #F59E0B
                    [0.984, 0.749, 0.141], // #FBBF24
                    [0.984, 0.573, 0.235], // #FB923C
                ],
                // Light Connected: emerald (#10B981) -> cyan (#06B6D4) -> lime (#84CC16)
                StatusMode::Connected => [
                    [0.063, 0.725, 0.506], // #10B981
                    [0.024, 0.714, 0.831], // #06B6D4
                    [0.518, 0.800, 0.086], // #84CC16
                ],
                // Light Error: rose (#F43F5E) -> coral (#FB7185) -> crimson (#E11D48)
                StatusMode::Error => [
                    [0.957, 0.247, 0.369], // #F43F5E
                    [0.984, 0.443, 0.522], // #FB7185
                    [0.882, 0.114, 0.282], // #E11D48
                ],
                StatusMode::Idle => match normalize_gradient_preset(preset) {
                    // Light default: vivid emerald (#059669) -> ocean blue (#0284C7) -> indigo (#4F46E5)
                    "wrapped" => [
                        [0.020, 0.588, 0.412], // #059669
                        [0.008, 0.518, 0.780], // #0284C7
                        [0.310, 0.275, 0.898], // #4F46E5
                    ],
                    "graphite" => [
                        [0.820, 0.847, 0.894],
                        [0.765, 0.800, 0.855],
                        [0.867, 0.890, 0.925],
                    ],
                    "matrix" => [
                        [0.655, 0.953, 0.816],
                        [0.647, 0.953, 0.988],
                        [0.851, 0.976, 0.616],
                    ],
                    "bios" => [
                        [0.647, 0.792, 0.992],
                        [0.749, 0.859, 0.996],
                        [0.780, 0.824, 0.996],
                    ],
                    "thermal" => [
                        [0.996, 0.843, 0.667],
                        [0.996, 0.910, 0.639],
                        [0.992, 0.745, 0.706],
                    ],
                    "cyberdeck" => [
                        [0.914, 0.745, 0.996],
                        [0.647, 0.925, 0.988],
                        [0.984, 0.749, 0.878],
                    ],
                    _ => [
                        [0.729, 0.902, 0.992],
                        [0.780, 0.882, 0.984],
                        [0.812, 0.957, 0.973],
                    ],
                },
            };
        }

        match mode {
            // Connecting: delicate dark amber-gold in Spotify dark theme
            StatusMode::Connecting => [
                [0.420, 0.235, 0.024],
                [0.480, 0.360, 0.045],
                [0.310, 0.160, 0.025],
            ],
            // Connected: delicate low-brightness Spotify emerald / teal
            StatusMode::Connected => [
                [0.024, 0.302, 0.212], // muted deep emerald
                [0.020, 0.314, 0.369], // muted deep teal
                [0.106, 0.255, 0.125], // dark sage
            ],
            // Error: muted crimson
            StatusMode::Error => [
                [0.451, 0.125, 0.153],
                [0.549, 0.165, 0.196],
                [0.298, 0.075, 0.098],
            ],
            StatusMode::Idle => match normalize_gradient_preset(preset) {
                // Default Spotify Wrapped: #4C35DE -> #4EA8DE -> #7CB518
                "wrapped" => [
                    [0.298, 0.208, 0.871], // #4C35DE
                    [0.306, 0.659, 0.871], // #4EA8DE
                    [0.486, 0.710, 0.094], // #7CB518
                ],
                "graphite" => [
                    [0.290, 0.322, 0.373],
                    [0.420, 0.455, 0.514],
                    [0.580, 0.620, 0.680],
                ],
                "matrix" => [
                    [0.059, 0.463, 0.329],
                    [0.086, 0.639, 0.494],
                    [0.486, 0.710, 0.094],
                ],
                "bios" => [
                    [0.145, 0.322, 0.749],
                    [0.220, 0.569, 0.898],
                    [0.396, 0.714, 0.965],
                ],
                "thermal" => [
                    [0.725, 0.196, 0.196],
                    [0.898, 0.471, 0.098],
                    [0.957, 0.745, 0.220],
                ],
                "cyberdeck" => [
                    [0.525, 0.180, 0.745],
                    [0.859, 0.220, 0.541],
                    [0.098, 0.745, 0.859],
                ],
                _ => [
                    [0.180, 0.420, 0.620],
                    [0.306, 0.659, 0.871],
                    [0.647, 0.851, 0.953],
                ],
            },
        }
    }

    fn status_rgb(mode: StatusMode) -> [f32; 3] {
        match mode {
            StatusMode::Idle => [140.0, 148.0, 160.0],
            StatusMode::Connecting => [255.0, 184.0, 0.0], // #FFB800
            StatusMode::Connected => [16.0, 185.0, 129.0], // #10B981
            StatusMode::Error => [204.0, 82.0, 90.0],
        }
    }

    /// Active 4-second banner/error event envelope: `(mode, rise, alpha, elapsed)`.
    fn active_event(&self, now: f64, anim_enabled: bool) -> Option<(StatusMode, f32, f32, f64)> {
        let start = self.event_started_at?;
        if self.event_mode == StatusMode::Idle {
            return None;
        }
        let elapsed = (now - start).max(0.0);
        if elapsed >= EVENT_DURATION {
            return None;
        }
        let rise = if !anim_enabled {
            1.0
        } else {
            let t = (elapsed / RISE_DURATION).clamp(0.0, 1.0) as f32;
            1.0 - (1.0 - t).powi(3)
        };
        let fade_out = if elapsed <= FADE_OUT_START {
            1.0
        } else {
            let t = ((elapsed - FADE_OUT_START) / (EVENT_DURATION - FADE_OUT_START))
                .clamp(0.0, 1.0) as f32;
            1.0 - t * t
        };
        let blink = if !anim_enabled {
            1.0
        } else {
            let freq = match self.event_mode {
                StatusMode::Error => 5.5,
                StatusMode::Connecting => 6.0,
                StatusMode::Connected => 3.0,
                StatusMode::Idle => 0.0,
            };
            0.60 + 0.40 * (0.5 + 0.5 * (elapsed * freq).sin() as f32)
        };
        Some((self.event_mode, rise, (fade_out * blink).clamp(0.0, 1.0), elapsed))
    }

    /// Advance smooth shader color blending & 4s localized status banners.
    pub(super) fn tick(
        &mut self,
        ctx: &Context,
        theme: &Theme,
        mode: StatusMode,
        preset: &str,
        status_message: &str,
        runtime_changed: bool,
    ) -> [[f32; 3]; 3] {
        let now = ctx.input(|i| i.time);
        let dt = self
            .last_time
            .map(|prev| (now - prev).clamp(0.0, 0.1) as f32)
            .unwrap_or(0.016);
        self.last_time = Some(now);

        let msg_changed = mode == StatusMode::Error
            && !status_message.is_empty()
            && status_message != self.last_message;
        if mode != self.last_mode || msg_changed || (runtime_changed && mode != StatusMode::Idle) {
            self.last_mode = mode;
            self.last_message = status_message.to_string();
            if mode != StatusMode::Idle {
                self.event_mode = mode;
                self.event_started_at = Some(now);
                self.event_label = match mode {
                    StatusMode::Error => {
                        let prefix = tr("Ошибка", &[]);
                        let short = status_message.trim();
                        if short.is_empty() {
                            prefix
                        } else {
                            let clipped: String = short.chars().take(42).collect();
                            format!("{prefix}: {clipped}")
                        }
                    }
                    StatusMode::Connecting => tr("Подключение", &[]),
                    StatusMode::Connected => tr("Подключено", &[]),
                    StatusMode::Idle => String::new(),
                };
            }
        }

        if mode == StatusMode::Connected {
            self.connected_since.get_or_insert(now);
        } else {
            self.connected_since = None;
        }

        let target_fade = if mode == StatusMode::Connected { 1.0 } else { 0.0 };
        let fade_diff = target_fade - self.connected_fade;
        if fade_diff.abs() > 0.01 {
            self.connected_fade += fade_diff * (dt * 4.0).min(1.0);
        } else {
            self.connected_fade = target_fade;
        }

        // After 3 seconds of Connected green, smoothly dim green by 80% (to 20%)
        // so the user's chosen background gradient shines back through.
        let green_mix = self.connected_green_mix(now);
        let dark = theme.dark;
        let target = if mode == StatusMode::Connected {
            let idle_pal = Self::target_palette(StatusMode::Idle, preset, dark);
            let conn_pal = Self::target_palette(StatusMode::Connected, preset, dark);
            let mut mixed = [[0.0_f32; 3]; 3];
            for b in 0..3 {
                for c in 0..3 {
                    mixed[b][c] = idle_pal[b][c] * (1.0 - green_mix) + conn_pal[b][c] * green_mix;
                }
            }
            mixed
        } else if mode == StatusMode::Error
            && self.active_event(now, theme.anim_fast > 0).is_none()
        {
            Self::target_palette(StatusMode::Idle, preset, dark)
        } else {
            Self::target_palette(mode, preset, dark)
        };
        let speed = if theme.anim_fast == 0 { 1.0 } else { (dt * 4.0).min(1.0) };
        let mut moving = false;
        let out = {
            let current = self.blended_cols.get_or_insert(target);
            for b in 0..3 {
                for c in 0..3 {
                    let diff = target[b][c] - current[b][c];
                    if diff.abs() > 0.002 {
                        current[b][c] += diff * speed;
                        moving = true;
                    } else {
                        current[b][c] = target[b][c];
                    }
                }
            }
            *current
        };

        // True 120 FPS+ background wave animation while window is active & focused;
        // strictly 0% GPU/CPU load when minimized or unfocused.
        let active = super::motion::window_active(ctx);
        if active && theme.anim_fast > 0 {
            ctx.request_repaint_after(Duration::from_micros(8333));
        } else if active && moving {
            ctx.request_repaint();
        }

        // Publish smoothed wave palette for Frosted Glass card diffusion.
        super::widgets::publish_frosted_backdrop(ctx, out);

        out
    }

    /// 1.0 for the first 3.0s of Connected, then smoothly dims by 80% (to 0.20) over 1.0s.
    fn connected_green_mix(&self, now: f64) -> f32 {
        let Some(since) = self.connected_since else {
            return 0.0;
        };
        let elapsed = (now - since).max(0.0);
        if elapsed <= 3.0 {
            1.0
        } else if elapsed >= 4.0 {
            0.20
        } else {
            let t = (elapsed - 3.0) as f32; // 0..1
            let ease = 1.0 - (1.0 - t).powi(3);
            1.0 - 0.80 * ease
        }
    }

    /// Paint the GLSL concentric wave + 1:1 physical-pixel film grain shader.
    pub(super) fn paint_noise_gradient(
        &mut self,
        ctx: &Context,
        painter: &Painter,
        rect: Rect,
        theme: &Theme,
        mode: StatusMode,
        cols: [[f32; 3]; 3],
        intensity: f32,
    ) {
        if !rect.is_positive() {
            return;
        }
        let intensity = intensity.clamp(0.0, 1.0);
        // Cool pearl (#E4EDF5) or matte charcoal (#131416) fallback behind callback,
        // plus a GPU-independent Mesh wave + 1:1 grain fallback if GLSL isn't available.
        let fallback_bg = if theme.dark {
            Color32::from_rgb(19, 20, 22) // #131416
        } else {
            Color32::from_rgb(228, 237, 245) // #E4EDF5
        };
        painter.rect_filled(rect, 0.0, fallback_bg);

        let now = if theme.anim_fast > 0 {
            ctx.input(|i| i.time) as f32
        } else {
            0.0
        };
        let breath = if mode == StatusMode::Connecting && theme.anim_fast > 0 {
            0.84 + 0.16 * (0.5 + 0.5 * (now * 2.8).sin())
        } else {
            1.0
        };
        // Always paint the animated Mesh wave gradient underneath the GLSL callback:
        // when GLSL renders (opaque alpha=1.0), it cleanly replaces this layer;
        // if any driver ever skips the GLSL callback, animated waves/islands still show!
        paint_mesh_wave_fallback(ctx, painter, rect, theme.dark, cols, now, breath, intensity);
        let dark = if theme.dark { 1.0_f32 } else { 0.0_f32 };
        let grain = if theme.dark { 0.115_f32 } else { 0.045_f32 }; // dense analog 1:1 grain
        let logical_w = rect.width();
        let logical_h = rect.height();
        let shader = Arc::clone(&self.shader);
        let attempted = Arc::clone(&self.shader_attempted);

        let callback = egui_glow::CallbackFn::new(move |info, glow_painter| {
            use glow::HasContext as _;
            let gl = glow_painter.gl();
            let mut guard = shader.lock();
            if guard.is_none() {
                let mut tried = attempted.lock();
                if !*tried {
                    *tried = true;
                    *guard = unsafe { WaveShaderProgram::compile(gl) };
                }
            }
            let Some(prog) = guard.as_ref() else {
                return;
            };
            let vp = info.viewport_in_pixels();
            unsafe {
                gl.disable(glow::DEPTH_TEST);
                gl.disable(glow::CULL_FACE);
                gl.use_program(Some(prog.program));
                gl.uniform_2_f32(
                    prog.u_resolution.as_ref(),
                    vp.width_px as f32,
                    vp.height_px as f32,
                );
                gl.uniform_2_f32(prog.u_logical_size.as_ref(), logical_w, logical_h);
                gl.uniform_1_f32(prog.u_time.as_ref(), now);
                gl.uniform_1_f32(prog.u_dark.as_ref(), dark);
                gl.uniform_1_f32(prog.u_grain.as_ref(), grain);
                gl.uniform_1_f32(prog.u_breath.as_ref(), breath);
                gl.uniform_1_f32(prog.u_intensity.as_ref(), intensity);
                gl.uniform_3_f32(prog.u_col0.as_ref(), cols[0][0], cols[0][1], cols[0][2]);
                gl.uniform_3_f32(prog.u_col1.as_ref(), cols[1][0], cols[1][1], cols[1][2]);
                gl.uniform_3_f32(prog.u_col2.as_ref(), cols[2][0], cols[2][1], cols[2][2]);
                gl.bind_vertex_array(Some(prog.vao));
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
                gl.bind_vertex_array(None);
                gl.use_program(None);
            }
        });

        painter.add(PaintCallback {
            rect,
            callback: Arc::new(callback),
        });
    }

    /// Paint the inward Metro-door perimeter glow:
    /// - `Idle`: completely off (`opacity = 0`).
    /// - `Connecting`: 2 chasing & pulsing amber (`#FFB800`) inward light pulses.
    /// - `Connected` (real VPN / `winws2.exe`): steady emerald (`#10B981`) inward glow.
    /// - `Error`: 4-second bottom-to-top soft crimson lightbox sweep that fades out.
    pub(super) fn paint_metro_perimeter(&self, ctx: &Context, theme: &Theme, live_mode: StatusMode) {
        let screen = ctx.viewport_rect();
        if !screen.is_positive() {
            return;
        }
        let now = ctx.input(|i| i.time);
        let painter = ctx.layer_painter(LayerId::new(
            Order::Foreground,
            Id::unique("remontyash-metro-vignette"),
        ));
        let depth = 18.0_f32;

        match live_mode {
            StatusMode::Idle => {}
            StatusMode::Connecting => {
                let pulse = if theme.anim_fast > 0 {
                    0.55 + 0.45 * (0.5 + 0.5 * (now * 6.5).sin() as f32)
                } else {
                    0.85
                };
                let amber = Color32::from_rgb(255, 184, 0);
                paint_inward_vignette(&painter, screen, depth, amber.gamma_multiply(0.14 * pulse));

                let perim = 2.0 * (screen.width() + screen.height());
                if perim > 40.0 {
                    let phase = if theme.anim_fast > 0 {
                        (now * 0.45).fract() as f32
                    } else {
                        0.0
                    };
                    let tail_len = (perim * 0.22).clamp(140.0, 380.0);
                    let steps = 14usize;
                    for impulse in 0..2 {
                        let head = ((phase + impulse as f32 * 0.5).fract()) * perim;
                        for s in 0..steps {
                            let t0 = s as f32 / steps as f32;
                            let t1 = (s + 1) as f32 / steps as f32;
                            let d0 = (head - t0 * tail_len).rem_euclid(perim);
                            let d1 = (head - t1 * tail_len).rem_euclid(perim);
                            let intensity = (1.0 - t0).powf(1.8) * (0.65 + 0.35 * pulse);
                            paint_inward_ribbon_segment(
                                &painter,
                                screen,
                                depth,
                                d0,
                                d1,
                                amber.gamma_multiply(0.58 * intensity),
                            );
                        }
                    }
                }
            }
            StatusMode::Connected => {
                let breathe = if theme.anim_fast > 0 {
                    0.86 + 0.14 * (0.5 + 0.5 * (now * 1.5).sin() as f32)
                } else {
                    1.0
                };
                // Full emerald for 3 seconds, then smoothly dimmed by 80% (to 20%).
                let strength = self.connected_fade.max(0.35) * breathe * self.connected_green_mix(now);
                let emerald = Color32::from_rgb(16, 185, 129);
                paint_inward_vignette(&painter, screen, depth, emerald.gamma_multiply(0.36 * strength));
            }
            StatusMode::Error => {
                // 4-second bottom-to-top soft crimson lightbox sweep that auto-fades out.
                if let Some((StatusMode::Error, rise, alpha, _)) =
                    self.active_event(now, theme.anim_fast > 0)
                {
                    let [r, g, b] = Self::status_rgb(StatusMode::Error);
                    let col = Color32::from_rgb(r as u8, g as u8, b as u8);
                    let sweep_top = screen.bottom() - screen.height() * rise;
                    let clipped = painter.with_clip_rect(Rect::from_min_max(
                        pos2(screen.left(), sweep_top),
                        screen.max,
                    ));
                    paint_inward_vignette(&clipped, screen, depth, col.gamma_multiply(0.34 * alpha));
                }
            }
        }
    }

    /// Paint the inline localized title bar status next to `RemontyashConnect`.
    pub(super) fn paint_title_label(
        &self,
        painter: &Painter,
        bar: Rect,
        theme: &Theme,
        app_name: &str,
        live_mode: StatusMode,
        now: f64,
    ) {
        let font_size = (13.5 * theme.font_scale) as f32;
        let center = bar.center();
        let name_galley = painter.layout_no_wrap(
            app_name.to_string(),
            FontId::proportional(font_size),
            theme.text_muted,
        );
        let name_size = name_galley.size();

        if let Some((ev_mode, _rise, alpha, elapsed)) = self.active_event(now, theme.anim_fast > 0) {
            let enter = (elapsed / 0.30).clamp(0.0, 1.0) as f32;
            let enter_ease = 1.0 - (1.0 - enter).powi(3);
            let exit = if elapsed <= FADE_OUT_START {
                0.0
            } else {
                ((elapsed - FADE_OUT_START) / (EVENT_DURATION - FADE_OUT_START)).clamp(0.0, 1.0)
                    as f32
            };
            let expand = (enter_ease * (1.0 - exit * exit)).clamp(0.0, 1.0);

            let [r, g, b] = Self::status_rgb(ev_mode);
            let status_col = Color32::from_rgb(r as u8, g as u8, b as u8);
            let pulse = 0.72 + 0.28 * alpha;

            let suffix = if ev_mode == StatusMode::Connecting {
                let dots = match ((elapsed * 3.0) as usize) % 4 {
                    0 => "",
                    1 => ".",
                    2 => "..",
                    _ => "...",
                };
                format!("  ·  {}{dots}", self.event_label)
            } else {
                format!("  ·  {}", self.event_label)
            };
            let status_galley = painter.layout_no_wrap(
                suffix,
                semibold(font_size),
                status_col.gamma_multiply(expand * pulse),
            );
            let status_size = status_galley.size();

            let combined_w = name_size.x + status_size.x * expand;
            let start_x = center.x - combined_w * 0.5;
            painter.galley(
                pos2(start_x, center.y - name_size.y * 0.5),
                name_galley,
                theme.text_muted,
            );
            painter.galley(
                pos2(
                    start_x + name_size.x + (1.0 - expand) * 6.0,
                    center.y - status_size.y * 0.5,
                ),
                status_galley,
                status_col.gamma_multiply(expand * pulse),
            );
        } else {
            if live_mode == StatusMode::Connected {
                let [r, g, b] = Self::status_rgb(StatusMode::Connected);
                let dot_col = Color32::from_rgb(r as u8, g as u8, b as u8);
                painter.circle_filled(
                    pos2(center.x - name_size.x * 0.5 - 9.0, center.y),
                    3.0,
                    dot_col,
                );
            }
            painter.galley(
                pos2(center.x - name_size.x * 0.5, center.y - name_size.y * 0.5),
                name_galley,
                theme.text_muted,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_mesh_wave_fallback(
    ctx: &Context,
    painter: &Painter,
    rect: Rect,
    dark: bool,
    cols: [[f32; 3]; 3],
    time: f32,
    breath: f32,
    intensity: f32,
) {
    let to_c32 = |rgb: [f32; 3], a: f32| -> Color32 {
        Color32::from_rgba_unmultiplied(
            (rgb[0] * 255.0).clamp(0.0, 255.0) as u8,
            (rgb[1] * 255.0).clamp(0.0, 255.0) as u8,
            (rgb[2] * 255.0).clamp(0.0, 255.0) as u8,
            (a * 255.0).clamp(0.0, 255.0) as u8,
        )
    };
    // Normalized to logical 1280x800 reference so appearance stays consistent across displays.
    let ref_dim = 1280.0_f32.min(rect.width().max(rect.height()) * 1.15);
    let draw_blob = |center: Pos2, radius: f32, col: Color32| {
        let mut mesh = Mesh::default();
        const SEGS: usize = 32;
        mesh.vertices.reserve(SEGS + 1);
        mesh.indices.reserve(SEGS * 3);
        mesh.vertices.push(Vertex {
            pos: center,
            uv: egui::epaint::WHITE_UV,
            color: col,
        });
        for i in 0..SEGS {
            let a = (i as f32 / SEGS as f32) * std::f32::consts::TAU;
            mesh.vertices.push(Vertex {
                pos: pos2(center.x + radius * a.cos(), center.y + radius * a.sin()),
                uv: egui::epaint::WHITE_UV,
                color: Color32::TRANSPARENT,
            });
        }
        for i in 0..SEGS as u32 {
            let next = (i + 1) % SEGS as u32;
            mesh.add_triangle(0, 1 + i, 1 + next);
        }
        painter.add(Shape::mesh(mesh));
    };

    if dark {
        let peak = [
            cols[2][0] * 0.45 + 0.8471 * 0.55,
            cols[2][1] * 0.45 + 0.9529 * 0.55,
            cols[2][2] * 0.45 + 0.8627 * 0.55,
        ];
        let core = [
            cols[2][0] * 0.28 + 0.9686 * 0.72,
            cols[2][1] * 0.28 + 0.6980 * 0.72,
            cols[2][2] * 0.28 + 0.4039 * 0.72,
        ];
        let islands = [
            pos2(
                rect.left() + rect.width() * (0.18 + 0.07 * (time * 0.45).sin()),
                rect.top() + rect.height() * (0.22 + 0.06 * (time * 0.35).cos()),
            ),
            pos2(
                rect.right() - rect.width() * (0.20 + 0.07 * (time * 0.40).cos()),
                rect.bottom() - rect.height() * (0.22 + 0.07 * (time * 0.50).sin()),
            ),
            pos2(
                rect.right() - rect.width() * (0.18 + 0.05 * (time * 0.55).sin()),
                rect.top() + rect.height() * (0.20 + 0.05 * (time * 0.42).sin()),
            ),
        ];
        let ramp = [
            (0.28, cols[0], 0.70),
            (0.21, cols[1], 0.78),
            (0.15, cols[2], 0.84),
            (0.10, peak, 0.88),
            (0.05, core, 0.90),
        ];
        for center in islands {
            for (r_frac, rgb, a) in ramp {
                draw_blob(center, ref_dim * r_frac, to_c32(rgb, a * breath * intensity));
            }
        }
    } else {
        let strength = 0.64 * breath * intensity;
        let dim = rect.width().max(rect.height());
        let blobs = [
            (
                pos2(
                    rect.left() + rect.width() * (0.10 + 0.12 * (time * 0.95).sin()),
                    rect.top() + rect.height() * (0.14 + 0.10 * (time * 0.85).cos()),
                ),
                dim * 0.64,
                cols[0],
            ),
            (
                pos2(
                    rect.right() - rect.width() * (0.10 + 0.12 * (time * 0.90).cos()),
                    rect.bottom() - rect.height() * (0.12 + 0.10 * (time * 1.05).sin()),
                ),
                dim * 0.68,
                cols[1],
            ),
            (
                pos2(
                    rect.right() - rect.width() * (0.14 + 0.10 * (time * 1.15).sin()),
                    rect.top() + rect.height() * (0.16 + 0.12 * (time * 0.80).sin()),
                ),
                dim * 0.54,
                cols[2],
            ),
        ];
        for (center, radius, rgb) in blobs {
            draw_blob(center, radius, to_c32(rgb, strength));
        }
    }

    // Tile 1:1 physical-pixel film grain across the full window even when GLSL
    // is skipped on an iGPU/driver, matching the crisp grain inside cards.
    let noise_id = super::widgets::card_noise_texture(ctx);
    let ppp = ctx.pixels_per_point();
    let uv = Rect::from_min_max(
        pos2(0.0, 0.0),
        pos2((rect.width() * ppp) / 128.0, (rect.height() * ppp) / 128.0),
    );
    painter.image(
        noise_id,
        rect,
        uv,
        Color32::from_white_alpha(if dark { 26 } else { 18 }),
    );
}

fn paint_inward_vignette(painter: &Painter, rect: Rect, depth: f32, edge_color: Color32) {
    let d = depth.min(rect.width() * 0.25).min(rect.height() * 0.25);
    if d <= 0.5 {
        return;
    }
    let inner = rect.shrink(d);
    let clear = Color32::TRANSPARENT;
    let outer_pts = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ];
    let inner_pts = [
        inner.left_top(),
        inner.right_top(),
        inner.right_bottom(),
        inner.left_bottom(),
    ];
    let mut mesh = Mesh::default();
    for p in outer_pts {
        mesh.vertices.push(Vertex { pos: p, uv: egui::epaint::WHITE_UV, color: edge_color });
    }
    for p in inner_pts {
        mesh.vertices.push(Vertex { pos: p, uv: egui::epaint::WHITE_UV, color: clear });
    }
    for i in 0..4u32 {
        let next = (i + 1) % 4;
        mesh.add_triangle(i, next, 4 + i);
        mesh.add_triangle(next, 4 + next, 4 + i);
    }
    painter.add(Shape::mesh(mesh));
}

fn perimeter_pair(rect: Rect, depth: f32, d: f32) -> (Pos2, Pos2, u8) {
    let w = rect.width().max(1.0);
    let h = rect.height().max(1.0);
    let perim = 2.0 * (w + h);
    let d = d.rem_euclid(perim);
    let inner = rect.shrink(depth);
    if d <= w {
        let t = d / w;
        (pos2(rect.left() + d, rect.top()), pos2(inner.left() + t * inner.width(), inner.top()), 0)
    } else if d <= w + h {
        let t = (d - w) / h;
        (pos2(rect.right(), rect.top() + (d - w)), pos2(inner.right(), inner.top() + t * inner.height()), 1)
    } else if d <= 2.0 * w + h {
        let t = (d - w - h) / w;
        (pos2(rect.right() - (d - w - h), rect.bottom()), pos2(inner.right() - t * inner.width(), inner.bottom()), 2)
    } else {
        let t = (d - 2.0 * w - h) / h;
        (pos2(rect.left(), rect.bottom() - (d - 2.0 * w - h)), pos2(inner.left(), inner.bottom() - t * inner.height()), 3)
    }
}

fn paint_inward_ribbon_segment(
    painter: &Painter,
    rect: Rect,
    depth: f32,
    d0: f32,
    d1: f32,
    edge_color: Color32,
) {
    let (o0, i0, e0) = perimeter_pair(rect, depth, d0);
    let (o1, i1, e1) = perimeter_pair(rect, depth, d1);
    if e0 != e1 {
        return;
    }
    let mut mesh = Mesh::default();
    let clear = Color32::TRANSPARENT;
    mesh.vertices.push(Vertex { pos: o0, uv: egui::epaint::WHITE_UV, color: edge_color });
    mesh.vertices.push(Vertex { pos: o1, uv: egui::epaint::WHITE_UV, color: edge_color });
    mesh.vertices.push(Vertex { pos: i1, uv: egui::epaint::WHITE_UV, color: clear });
    mesh.vertices.push(Vertex { pos: i0, uv: egui::epaint::WHITE_UV, color: clear });
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}
