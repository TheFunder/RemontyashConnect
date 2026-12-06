//! Signature Remontyash Relay visual identity:
//! 1. **Deterministic Fixed-Resolution fBm / Wave Texture + 1:1 Film Grain**:
//!    - Renders the background gradient/waves into a fixed-resolution (`320x200`)
//!      `TextureOptions::LINEAR` texture using hardcoded per-preset wave constants
//!      (zero random seed, 100% identical across displays, DPI, and GPU drivers).
//!    - Dark mode: deep matte charcoal (`#131416`) covering ~60–70% of the canvas
//!      with smooth biomorphic domain-warped fBm islands.
//!    - Light mode: vivid organic waves over cool pearl (`#E4EDF5`).
//!    - Crisp 1:1 physical-pixel monochrome film grain composited over the full viewport.
//! 2. **Metro-Door Inward Perimeter Glow**:
//!    - `Idle`: off (`opacity = 0`).
//!    - `Connecting`: 2 smooth chasing amber (`#FFB800`) inward light pulses.
//!    - `Connected` (strictly after real VPN connection or active `winws2.exe`):
//!      clean, steady emerald (`#10B981`) inward perimeter glow.
//!    - `Error`: 4-second bottom-to-top soft crimson lightbox sweep that fades out.
//! 3. **Localized Inline Title-Bar Status** (via `lumen_core::i18n::tr`).

use std::sync::OnceLock;
use std::time::Duration;

use egui::epaint::Vertex;
use egui::{
    Color32, ColorImage, Context, FontId, Id, LayerId, Mesh, Order, Painter, Pos2, Rect, Shape,
    TextureHandle, TextureOptions, Vec2, pos2,
};
use lumen_core::i18n::tr;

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

/// Fixed internal canvas resolution for the fBm/wave layer (`16:10`, DPI-independent).
const BG_W: usize = 320;
const BG_H: usize = 200;
const BG_ASPECT: f32 = BG_W as f32 / BG_H as f32;

const DARK_BG_RGB: [f32; 3] = [19.0 / 255.0, 20.0 / 255.0, 22.0 / 255.0]; // #131416
const LIGHT_BG_RGB: [f32; 3] = [228.0 / 255.0, 237.0 / 255.0, 245.0 / 255.0]; // #E4EDF5

/// Hardcoded deterministic wave phases & frequencies per preset (zero RNG/hash seed).
struct PresetWaveParams {
    freq: f32,
    phase_q: [f32; 4],
    phase_r: [f32; 4],
    phase_fin: [f32; 2],
    light_freq: [f32; 2],
    light_phase: [f32; 2],
}

fn preset_wave_params(preset: &str) -> &'static PresetWaveParams {
    match normalize_gradient_preset(preset) {
        "wrapped" => &PresetWaveParams {
            freq: 2.25,
            phase_q: [0.0, 0.0, 5.2, 1.3],
            phase_r: [1.7, 9.2, 8.3, 2.8],
            phase_fin: [0.35, -0.25],
            light_freq: [11.5, 10.5],
            light_phase: [0.0, 0.0],
        },
        "graphite" => &PresetWaveParams {
            freq: 1.95,
            phase_q: [2.4, -1.8, 7.6, 3.1],
            phase_r: [4.1, 6.5, 11.2, 1.4],
            phase_fin: [1.85, 2.15],
            light_freq: [9.0, 8.2],
            light_phase: [1.1, 2.3],
        },
        "matrix" => &PresetWaveParams {
            freq: 2.55,
            phase_q: [-3.1, 4.7, 9.4, -2.2],
            phase_r: [6.8, 3.9, 14.5, 5.7],
            phase_fin: [-2.40, 1.30],
            light_freq: [13.0, 11.8],
            light_phase: [2.2, 0.7],
        },
        "bios" => &PresetWaveParams {
            freq: 2.10,
            phase_q: [4.8, 2.1, -1.9, 6.4],
            phase_r: [2.9, 11.4, 5.6, 7.8],
            phase_fin: [3.10, -1.60],
            light_freq: [10.2, 9.6],
            light_phase: [0.9, 3.8],
        },
        "thermal" => &PresetWaveParams {
            freq: 2.40,
            phase_q: [6.2, -3.5, 3.3, 8.1],
            phase_r: [9.4, 2.6, 1.8, 12.1],
            phase_fin: [-1.15, -2.75],
            light_freq: [12.4, 11.0],
            light_phase: [3.1, 1.5],
        },
        "cyberdeck" => &PresetWaveParams {
            freq: 2.70,
            phase_q: [-5.4, 1.9, 8.8, -4.6],
            phase_r: [7.3, 13.8, 4.2, 6.1],
            phase_fin: [2.65, 3.40],
            light_freq: [14.2, 12.6],
            light_phase: [1.7, 4.4],
        },
        // "silicon"
        _ => &PresetWaveParams {
            freq: 2.05,
            phase_q: [1.5, 5.9, -4.3, 2.7],
            phase_r: [5.5, 4.4, 10.1, 9.3],
            phase_fin: [-3.20, 0.85],
            light_freq: [9.8, 9.2],
            light_phase: [4.2, 2.1],
        },
    }
}

fn sin_lut() -> &'static [f32; 1024] {
    static LUT: OnceLock<[f32; 1024]> = OnceLock::new();
    LUT.get_or_init(|| {
        std::array::from_fn(|i| ((i as f32 / 1024.0) * std::f32::consts::TAU).sin())
    })
}

#[inline(always)]
fn fast_sin(x: f32) -> f32 {
    let lut = sin_lut();
    let wrapped = (x * (1024.0 / std::f32::consts::TAU)).rem_euclid(1024.0);
    let idx = wrapped as usize & 1023;
    let next = (idx + 1) & 1023;
    let frac = wrapped - (wrapped as u32) as f32;
    lut[idx] + (lut[next] - lut[idx]) * frac
}

#[inline(always)]
fn fast_cos(x: f32) -> f32 {
    fast_sin(x + std::f32::consts::FRAC_PI_2)
}

/// Deterministic integer-lattice hash in `[0.0, 1.0)` — identical across all CPUs/GPUs.
#[inline(always)]
fn hash2i(ix: i32, iy: i32) -> f32 {
    let mut h = (ix as u32)
        .wrapping_mul(0x9E37_79B1)
        ^ (iy as u32).wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h & 0x00FF_FFFF) as f32 * (1.0 / 16_777_216.0)
}

#[inline(always)]
fn vnoise(x: f32, y: f32) -> f32 {
    let fx = x.floor();
    let fy = y.floor();
    let ix = fx as i32;
    let iy = fy as i32;
    let dx = x - fx;
    let dy = y - fy;
    let ux = dx * dx * (3.0 - 2.0 * dx);
    let uy = dy * dy * (3.0 - 2.0 * dy);
    let a = hash2i(ix, iy);
    let b = hash2i(ix.wrapping_add(1), iy);
    let c = hash2i(ix, iy.wrapping_add(1));
    let d = hash2i(ix.wrapping_add(1), iy.wrapping_add(1));
    let ab = a + (b - a) * ux;
    let cd = c + (d - c) * ux;
    ab + (cd - ab) * uy
}

#[inline]
fn fbm_octaves<const N: usize>(mut x: f32, mut y: f32) -> f32 {
    let mut v = 0.0_f32;
    let mut amp = 0.5_f32;
    for _ in 0..N {
        v += amp * vnoise(x, y);
        let nx = (0.80 * x - 0.60 * y) * 2.03 + 13.7;
        let ny = (0.60 * x + 0.80 * y) * 2.03 + 29.1;
        x = nx;
        y = ny;
        amp *= 0.5;
    }
    v
}

#[inline(always)]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline(always)]
fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

#[inline(always)]
fn to_c32_rgb(rgb: [f32; 3]) -> Color32 {
    Color32::from_rgb(
        (rgb[0] * 255.0).round().clamp(0.0, 255.0) as u8,
        (rgb[1] * 255.0).round().clamp(0.0, 255.0) as u8,
        (rgb[2] * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

/// Render the fixed `320x200` fBm / wave frame deterministically onto `pixels`.
fn render_bg_pixels(
    pixels: &mut Vec<Color32>,
    dark: bool,
    cols: [[f32; 3]; 3],
    intensity: f32,
    breath: f32,
    now: f32,
    preset: &str,
) {
    pixels.clear();
    pixels.reserve(BG_W * BG_H);
    let wp = preset_wave_params(preset);

    if dark {
        let t = now * 0.14;
        let c_peak = lerp3(cols[2], [0.8471, 0.9529, 0.8627], 0.55); // #D8F3DC
        let c_core = lerp3(cols[2], [0.9686, 0.6980, 0.4039], 0.72); // #F7B267
        let inv_w = 1.0 / BG_W as f32;
        let inv_h = 1.0 / BG_H as f32;

        for y in 0..BG_H {
            let py = ((y as f32 + 0.5) * inv_h - 0.5) * wp.freq;
            for x in 0..BG_W {
                let px = ((x as f32 + 0.5) * inv_w - 0.5) * wp.freq;
                let qx = fbm_octaves::<3>(px + wp.phase_q[0] + t * 0.55, py + wp.phase_q[1] - t * 0.42);
                let qy = fbm_octaves::<3>(px + wp.phase_q[2] - t * 0.38, py + wp.phase_q[3] + t * 0.48);
                let rx = fbm_octaves::<3>(px + 2.1 * qx + wp.phase_r[0] + t * 0.25, py + 2.1 * qy + wp.phase_r[1] + t * 0.25);
                let ry = fbm_octaves::<3>(px + 2.1 * qx + wp.phase_r[2] - t * 0.22, py + 2.1 * qy + wp.phase_r[3] - t * 0.22);
                let raw = fbm_octaves::<4>(px + 1.85 * rx + wp.phase_fin[0], py + 1.85 * ry + wp.phase_fin[1]);
                // Normalize 4-octave sum (max 0.9375, mean 0.46875) & expand contrast around 0.50
                // so v < 0.54 keeps ~60-68% clean matte #131416 while bright cores reach #D8F3DC / #F7B267.
                let n = raw * (1.0 / 0.9375);
                let v = (((n - 0.50) * 2.45 + 0.380) * breath).clamp(0.0, 1.0);

                let mut island = DARK_BG_RGB;
                if v > 0.54 {
                    island = lerp3(island, cols[0], smoothstep(0.54, 0.62, v));
                    island = lerp3(island, cols[1], smoothstep(0.62, 0.71, v));
                    island = lerp3(island, cols[2], smoothstep(0.71, 0.81, v));
                    island = lerp3(island, c_peak, smoothstep(0.81, 0.90, v));
                    island = lerp3(island, c_core, smoothstep(0.90, 1.00, v));
                }
                pixels.push(to_c32_rgb(lerp3(DARK_BG_RGB, island, intensity)));
            }
        }
    } else {
        let t = now * 0.42;
        let inv_w = 1.0 / BG_W as f32;
        let inv_h = 1.0 / BG_H as f32;

        for y in 0..BG_H {
            let uv_y = (y as f32 + 0.5) * inv_h;
            let wy_base = fast_sin(uv_y * 4.2 + t + wp.light_phase[0]) * 0.075;
            let wy_cross = fast_sin(uv_y * 3.4 + t * 0.6 + wp.light_phase[0]) * 0.045;
            let x_blend_y = (uv_y - 0.5) * 1.62;

            for x in 0..BG_W {
                let uv_x = (x as f32 + 0.5) * inv_w;
                let wx = uv_x
                    + wy_base
                    + fast_cos(uv_x * 3.1 - t * 0.7 + wp.light_phase[1]) * 0.045;
                let wy = uv_y
                    + fast_cos(uv_x * 3.8 - t * 0.85 + wp.light_phase[1]) * 0.075
                    + wy_cross;

                let dx1 = (wx - 0.08) * (BG_ASPECT * 0.78);
                let dy1 = wy - 0.94;
                let d1 = (dx1 * dx1 + dy1 * dy1).sqrt();

                let dx2 = (wx - 0.92) * (BG_ASPECT * 0.78);
                let dy2 = wy - 0.06;
                let d2 = (dx2 * dx2 + dy2 * dy2).sqrt();

                let wave1 = 0.5 + 0.5 * fast_sin(d1 * wp.light_freq[0] - t * 1.4 + wp.light_phase[0]);
                let wave2 = 0.5 + 0.5 * fast_sin(d2 * wp.light_freq[1] + t * 1.2 + wp.light_phase[1]);
                let band = wave1 + (wave2 - wave1) * smoothstep(0.25, 0.75, uv_x);

                let mut grad = lerp3(cols[0], cols[1], smoothstep(0.05, 0.58, band));
                grad = lerp3(
                    grad,
                    cols[2],
                    smoothstep(0.45, 0.96, wave2 * 0.7 + (1.0 - wave1) * 0.3),
                );

                let cx = (uv_x - 0.5) * 1.42;
                let radial = (cx * cx + x_blend_y * x_blend_y).sqrt();
                let edge_mask = smoothstep(0.24, 0.96, radial);
                let wave_envelope = edge_mask * (0.58 + 0.42 * (wave1 + wave2) * 0.5) * breath;
                let mix_t = (wave_envelope * 0.76 * intensity).clamp(0.0, 0.88);
                pixels.push(to_c32_rgb(lerp3(LIGHT_BG_RGB, grad, mix_t)));
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct BgRenderKey {
    dark: bool,
    cols_q: [[u8; 3]; 3],
    intensity_q: u8,
    breath_q: u8,
    preset: &'static str,
}

/// Persistent per-window state for deterministic background texture, color transitions & timers.
#[derive(Default)]
pub(super) struct StatusFx {
    bg_texture: Option<TextureHandle>,
    bg_pixels: Vec<Color32>,
    last_bg_gen_time: f64,
    last_bg_key: Option<BgRenderKey>,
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

    /// Paint the deterministic fixed-resolution fBm / wave texture + 1:1 physical-pixel film grain.
    pub(super) fn paint_noise_gradient(
        &mut self,
        ctx: &Context,
        painter: &Painter,
        rect: Rect,
        theme: &Theme,
        mode: StatusMode,
        cols: [[f32; 3]; 3],
        intensity: f32,
        preset: &str,
    ) {
        if !rect.is_positive() {
            return;
        }
        let intensity = intensity.clamp(0.0, 1.0);
        let now_f64 = if theme.anim_fast > 0 {
            ctx.input(|i| i.time)
        } else {
            0.0
        };
        let now = now_f64 as f32;
        let breath = if mode == StatusMode::Connecting && theme.anim_fast > 0 {
            0.84 + 0.16 * (0.5 + 0.5 * fast_sin(now * 2.8))
        } else {
            1.0
        };
        let preset_id = normalize_gradient_preset(preset);
        let q_u8 = |v: f32| -> u8 { (v * 255.0).round().clamp(0.0, 255.0) as u8 };
        let key = BgRenderKey {
            dark: theme.dark,
            cols_q: [
                [q_u8(cols[0][0]), q_u8(cols[0][1]), q_u8(cols[0][2])],
                [q_u8(cols[1][0]), q_u8(cols[1][1]), q_u8(cols[1][2])],
                [q_u8(cols[2][0]), q_u8(cols[2][1]), q_u8(cols[2][2])],
            ],
            intensity_q: q_u8(intensity),
            breath_q: q_u8(breath),
            preset: preset_id,
        };

        let needs_regen = self.bg_texture.is_none()
            || self.last_bg_key != Some(key)
            || (theme.anim_fast > 0 && (now_f64 - self.last_bg_gen_time).abs() >= 0.016);

        if needs_regen {
            render_bg_pixels(
                &mut self.bg_pixels,
                theme.dark,
                cols,
                intensity,
                breath,
                now,
                preset_id,
            );
            let img = ColorImage {
                size: [BG_W, BG_H],
                source_size: Vec2::new(BG_W as f32, BG_H as f32),
                pixels: self.bg_pixels.clone(),
            };
            if let Some(handle) = self.bg_texture.as_mut() {
                handle.set(img, TextureOptions::LINEAR);
            } else {
                self.bg_texture = Some(ctx.load_texture(
                    "remontyash-bg-fbm",
                    img,
                    TextureOptions::LINEAR,
                ));
            }
            self.last_bg_gen_time = now_f64;
            self.last_bg_key = Some(key);
        }

        if let Some(tex) = self.bg_texture.as_ref() {
            painter.image(
                tex.id(),
                rect,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }

        // Tile 1:1 physical-pixel monochrome film grain across the full window.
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
            Color32::from_white_alpha(if theme.dark { 26 } else { 18 }),
        );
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_bg_generation_is_deterministic_and_preserves_matte_balance() {
        let cols = StatusFx::target_palette(StatusMode::Idle, "wrapped", true);
        let mut a = Vec::new();
        let mut b = Vec::new();
        render_bg_pixels(&mut a, true, cols, 1.0, 1.0, 0.0, "wrapped");
        render_bg_pixels(&mut b, true, cols, 1.0, 1.0, 0.0, "wrapped");

        assert_eq!(a.len(), BG_W * BG_H);
        assert_eq!(a, b);

        let dark_bg = Color32::from_rgb(19, 20, 22);
        let dark_count = a.iter().filter(|&&c| c == dark_bg).count();
        let bright_count = a.iter().filter(|&&c| c.r() > 120 || c.g() > 140).count();
        let dark_ratio = dark_count as f32 / a.len() as f32;
        let bright_ratio = bright_count as f32 / a.len() as f32;
        assert!(
            (0.54..=0.76).contains(&dark_ratio),
            "expected ~55-75% #131416 matte ratio, got {dark_ratio:.3}"
        );
        assert!(
            bright_ratio >= 0.01,
            "expected bright island contours, got bright_ratio={bright_ratio:.4}"
        );
    }

    #[test]
    fn presets_produce_distinct_deterministic_frames_and_respect_zero_intensity() {
        let wrapped_cols = StatusFx::target_palette(StatusMode::Idle, "wrapped", true);
        let mut zero_dark = Vec::new();
        render_bg_pixels(&mut zero_dark, true, wrapped_cols, 0.0, 1.0, 1.25, "wrapped");
        assert!(zero_dark.iter().all(|&c| c == Color32::from_rgb(19, 20, 22)));

        let mut zero_light = Vec::new();
        render_bg_pixels(&mut zero_light, false, wrapped_cols, 0.0, 1.0, 1.25, "wrapped");
        assert!(zero_light.iter().all(|&c| c == Color32::from_rgb(228, 237, 245)));

        let mut prev: Option<Vec<Color32>> = None;
        for &(id, _) in GRADIENT_PRESETS {
            let cols = StatusFx::target_palette(StatusMode::Idle, id, true);
            let mut buf = Vec::new();
            render_bg_pixels(&mut buf, true, cols, 1.0, 1.0, 0.5, id);
            if let Some(p) = prev.as_ref() {
                assert_ne!(&buf, p, "preset {id} matched previous preset frame");
            }
            prev = Some(buf);
        }
    }
}
