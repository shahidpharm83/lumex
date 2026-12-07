use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Posture {
    Single,
    Fold2,
    Fold3,
    Grid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlatformStyle {
    Android,
    Ios,
    #[serde(alias = "harmonyos")]
    Harmony,
    MacOs,
    Windows,
    Linux,
    Web,
    Embedded,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct ViewportConfig {
    pub width_px: u32,
    pub height_px: u32,
    pub scale: f32,
    pub safe_top_dp: f32,
    pub safe_bottom_dp: f32,
    pub posture: Posture,
    pub platform: PlatformStyle,
    pub dark_mode: bool,
}

impl Default for ViewportConfig {
    fn default() -> Self {
        Self {
            width_px: 320,
            height_px: 520,
            scale: 1.0,
            safe_top_dp: 0.0,
            safe_bottom_dp: 0.0,
            posture: Posture::Single,
            platform: PlatformStyle::Android,
            dark_mode: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct PanelBox {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub rgba: [u8; 4],
}

#[derive(Debug, Clone, Copy)]
struct ThemePalette {
    accent: [u8; 4],
    surface: [u8; 4],
    surface_alt: [u8; 4],
    background: [u8; 4],
    text: [u8; 4],
    muted: [u8; 4],
    border: [u8; 4],
}

#[derive(Debug, Clone)]
pub struct LumexEmulatorEngine {
    pub active_panel: usize,
    pub tap_count: u32,
}

impl Default for LumexEmulatorEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameRequest {
    pub config: ViewportConfig,
    #[serde(default)]
    pub active_panel: usize,
    #[serde(default)]
    pub tap_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TapRequest {
    pub config: ViewportConfig,
    pub x: u32,
    pub y: u32,
    #[serde(default)]
    pub active_panel: usize,
    #[serde(default)]
    pub tap_count: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct FrameResponse {
    pub width_px: u32,
    pub height_px: u32,
    pub rgba_base64: String,
    pub panels: Vec<PanelBox>,
    pub active_panel: usize,
    pub tap_count: u32,
    pub engine: &'static str,
}

impl LumexEmulatorEngine {
    pub fn new() -> Self {
        Self {
            active_panel: 0,
            tap_count: 0,
        }
    }

    fn palette(platform: PlatformStyle, dark_mode: bool) -> ThemePalette {
        let dark = match platform {
            PlatformStyle::Android => ThemePalette {
                accent: [165, 180, 252, 255],
                surface: [30, 27, 75, 255],
                surface_alt: [49, 46, 129, 255],
                background: [15, 10, 46, 255],
                text: [224, 231, 255, 255],
                muted: [129, 140, 248, 255],
                border: [55, 48, 163, 255],
            },
            PlatformStyle::Ios => ThemePalette {
                accent: [56, 189, 248, 255],
                surface: [12, 26, 46, 255],
                surface_alt: [30, 58, 95, 255],
                background: [6, 16, 32, 255],
                text: [241, 245, 249, 255],
                muted: [125, 211, 252, 255],
                border: [30, 58, 95, 255],
            },
            PlatformStyle::Harmony => ThemePalette {
                accent: [34, 211, 238, 255],
                surface: [10, 32, 48, 255],
                surface_alt: [22, 78, 99, 255],
                background: [5, 17, 26, 255],
                text: [224, 247, 250, 255],
                muted: [103, 232, 249, 255],
                border: [22, 78, 99, 255],
            },
            PlatformStyle::MacOs => ThemePalette {
                accent: [192, 132, 252, 255],
                surface: [26, 10, 46, 255],
                surface_alt: [68, 17, 106, 255],
                background: [13, 5, 24, 255],
                text: [243, 232, 255, 255],
                muted: [216, 180, 254, 255],
                border: [68, 17, 106, 255],
            },
            PlatformStyle::Windows => ThemePalette {
                accent: [96, 165, 250, 255],
                surface: [15, 26, 46, 255],
                surface_alt: [30, 58, 95, 255],
                background: [8, 15, 28, 255],
                text: [219, 234, 254, 255],
                muted: [147, 197, 253, 255],
                border: [30, 58, 95, 255],
            },
            PlatformStyle::Linux => ThemePalette {
                accent: [251, 191, 36, 255],
                surface: [28, 26, 10, 255],
                surface_alt: [113, 63, 18, 255],
                background: [16, 15, 4, 255],
                text: [254, 249, 195, 255],
                muted: [253, 230, 138, 255],
                border: [113, 63, 18, 255],
            },
            PlatformStyle::Web => ThemePalette {
                accent: [249, 115, 22, 255],
                surface: [15, 26, 16, 255],
                surface_alt: [20, 83, 45, 255],
                background: [5, 12, 6, 255],
                text: [236, 253, 245, 255],
                muted: [134, 239, 172, 255],
                border: [20, 83, 45, 255],
            },
            PlatformStyle::Embedded => ThemePalette {
                accent: [74, 222, 128, 255],
                surface: [2, 26, 6, 255],
                surface_alt: [20, 83, 45, 255],
                background: [1, 13, 3, 255],
                text: [220, 252, 231, 255],
                muted: [134, 239, 172, 255],
                border: [20, 83, 45, 255],
            },
        };
        if dark_mode {
            dark
        } else {
            ThemePalette {
                accent: dark.accent,
                surface: [248, 250, 252, 255],
                surface_alt: [226, 232, 240, 255],
                background: [255, 255, 255, 255],
                text: [15, 23, 42, 255],
                muted: [71, 85, 105, 255],
                border: [203, 213, 225, 255],
            }
        }
    }

    pub fn compute_panels(&self, cfg: &ViewportConfig) -> Vec<PanelBox> {
        let top_px = (cfg.safe_top_dp.max(0.0) * cfg.scale).round() as u32;
        let bottom_px = (cfg.safe_bottom_dp.max(0.0) * cfg.scale).round() as u32;
        let usable_h = cfg.height_px.saturating_sub(top_px + bottom_px);
        let usable_w = cfg.width_px;

        let palette = Self::palette(cfg.platform, cfg.dark_mode);
        let (bg_a, bg_b, bg_c) = (palette.surface, palette.surface_alt, palette.background);

        let gap = (8.0 * cfg.scale).round() as u32;

        match cfg.posture {
            Posture::Single => vec![PanelBox {
                x: 0,
                y: top_px,
                w: usable_w,
                h: usable_h,
                rgba: bg_a,
            }],
            Posture::Fold2 => {
                let half_w = usable_w.saturating_sub(gap) / 2;
                vec![
                    PanelBox {
                        x: 0,
                        y: top_px,
                        w: half_w,
                        h: usable_h,
                        rgba: bg_a,
                    },
                    PanelBox {
                        x: half_w + gap,
                        y: top_px,
                        w: usable_w.saturating_sub(half_w + gap),
                        h: usable_h,
                        rgba: bg_b,
                    },
                ]
            }
            Posture::Fold3 => {
                let third_w = usable_w.saturating_sub(gap * 2) / 3;
                let x2 = third_w + gap;
                let x3 = (third_w + gap) * 2;
                vec![
                    PanelBox {
                        x: 0,
                        y: top_px,
                        w: third_w,
                        h: usable_h,
                        rgba: bg_a,
                    },
                    PanelBox {
                        x: x2,
                        y: top_px,
                        w: third_w,
                        h: usable_h,
                        rgba: bg_b,
                    },
                    PanelBox {
                        x: x3,
                        y: top_px,
                        w: usable_w.saturating_sub(x3),
                        h: usable_h,
                        rgba: bg_c,
                    },
                ]
            }
            Posture::Grid => {
                let half_w = usable_w.saturating_sub(gap) / 2;
                let half_h = usable_h.saturating_sub(gap) / 2;
                vec![
                    PanelBox {
                        x: 0,
                        y: top_px,
                        w: half_w,
                        h: half_h,
                        rgba: bg_a,
                    },
                    PanelBox {
                        x: half_w + gap,
                        y: top_px,
                        w: usable_w.saturating_sub(half_w + gap),
                        h: half_h,
                        rgba: bg_b,
                    },
                    PanelBox {
                        x: 0,
                        y: top_px + half_h + gap,
                        w: half_w,
                        h: usable_h.saturating_sub(half_h + gap),
                        rgba: bg_c,
                    },
                    PanelBox {
                        x: half_w + gap,
                        y: top_px + half_h + gap,
                        w: usable_w.saturating_sub(half_w + gap),
                        h: usable_h.saturating_sub(half_h + gap),
                        rgba: bg_a,
                    },
                ]
            }
        }
    }

    fn set_pixel(buf: &mut [u8], canvas_w: u32, canvas_h: u32, x: u32, y: u32, rgba: [u8; 4]) {
        if x >= canvas_w || y >= canvas_h {
            return;
        }
        let idx = ((y * canvas_w + x) * 4) as usize;
        if idx + 3 < buf.len() {
            buf[idx..idx + 4].copy_from_slice(&rgba);
        }
    }

    pub fn fill_rect(
        buf: &mut [u8],
        canvas_w: u32,
        canvas_h: u32,
        x: u32,
        y: u32,
        w: u32,
        h: u32,
        rgba: [u8; 4],
    ) {
        let x_end = x.saturating_add(w).min(canvas_w);
        let y_end = y.saturating_add(h).min(canvas_h);
        for py in y..y_end {
            for px in x..x_end {
                Self::set_pixel(buf, canvas_w, canvas_h, px, py, rgba);
            }
        }
    }

    pub fn draw_rect_border(
        buf: &mut [u8],
        canvas_w: u32,
        canvas_h: u32,
        x: u32,
        y: u32,
        w: u32,
        h: u32,
        thickness: u32,
        rgba: [u8; 4],
    ) {
        if w == 0 || h == 0 || thickness == 0 {
            return;
        }
        let t = thickness.min(w / 2).min(h / 2).max(1);
        Self::fill_rect(buf, canvas_w, canvas_h, x, y, w, t, rgba);
        Self::fill_rect(
            buf,
            canvas_w,
            canvas_h,
            x,
            y.saturating_add(h).saturating_sub(t),
            w,
            t,
            rgba,
        );
        Self::fill_rect(buf, canvas_w, canvas_h, x, y, t, h, rgba);
        Self::fill_rect(
            buf,
            canvas_w,
            canvas_h,
            x.saturating_add(w).saturating_sub(t),
            y,
            t,
            h,
            rgba,
        );
    }

    fn glyph_5x7(ch: char) -> [u8; 7] {
        match ch.to_ascii_uppercase() {
            'A' => [
                0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
            ],
            'B' => [
                0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
            ],
            'C' => [
                0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
            ],
            'D' => [
                0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100,
            ],
            'E' => [
                0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
            ],
            'F' => [
                0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
            ],
            'G' => [
                0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01111,
            ],
            'H' => [
                0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
            ],
            'I' => [
                0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
            ],
            'L' => [
                0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
            ],
            'M' => [
                0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
            ],
            'N' => [
                0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
            ],
            'O' => [
                0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
            ],
            'P' => [
                0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
            ],
            'R' => [
                0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
            ],
            'S' => [
                0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
            ],
            'T' => [
                0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
            ],
            'U' => [
                0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
            ],
            'V' => [
                0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
            ],
            'W' => [
                0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001,
            ],
            '0' => [
                0b01110, 0b10011, 0b10101, 0b10101, 0b11001, 0b10001, 0b01110,
            ],
            '1' => [
                0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
            ],
            '2' => [
                0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111,
            ],
            '3' => [
                0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
            ],
            '4' => [
                0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
            ],
            '5' => [
                0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
            ],
            '6' => [
                0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110,
            ],
            '7' => [
                0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
            ],
            '8' => [
                0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
            ],
            '9' => [
                0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110,
            ],
            ':' => [
                0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000,
            ],
            '-' => [
                0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
            ],
            '[' => [
                0b01110, 0b01000, 0b01000, 0b01000, 0b01000, 0b01000, 0b01110,
            ],
            ']' => [
                0b01110, 0b00010, 0b00010, 0b00010, 0b00010, 0b00010, 0b01110,
            ],
            ' ' => [
                0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000,
            ],
            _ => [
                0b11111, 0b00001, 0b00010, 0b00100, 0b00100, 0b00000, 0b00100,
            ],
        }
    }

    pub fn draw_text(
        buf: &mut [u8],
        canvas_w: u32,
        canvas_h: u32,
        x: u32,
        y: u32,
        text: &str,
        scale: u32,
        rgba: [u8; 4],
    ) {
        let s = scale.max(1);
        let advance_x = 6 * s;
        for (idx, ch) in text.chars().enumerate() {
            let glyph = Self::glyph_5x7(ch);
            let char_x = x.saturating_add((idx as u32) * advance_x);
            for (row_idx, &bits) in glyph.iter().enumerate() {
                for col_idx in 0..5 {
                    let bit_set = (bits & (1u8 << (4 - col_idx))) != 0;
                    if bit_set {
                        let px = char_x.saturating_add(col_idx * s);
                        let py = y.saturating_add((row_idx as u32) * s);
                        Self::fill_rect(buf, canvas_w, canvas_h, px, py, s, s, rgba);
                    }
                }
            }
        }
    }

    pub fn render_rgba_frame(&self, cfg: &ViewportConfig) -> Vec<u8> {
        let palette = Self::palette(cfg.platform, cfg.dark_mode);
        let mut buf = vec![0u8; (cfg.width_px * cfg.height_px * 4) as usize];
        Self::fill_rect(
            &mut buf,
            cfg.width_px,
            cfg.height_px,
            0,
            0,
            cfg.width_px,
            cfg.height_px,
            palette.background,
        );

        let panels = self.compute_panels(cfg);
        let border_thickness = (cfg.scale.round() as u32).max(2);
        let text_scale = (cfg.scale.round() as u32).max(2);
        let pad = (12.0 * cfg.scale).round() as u32;
        let text_color = palette.text;

        for (idx, p) in panels.iter().enumerate() {
            let is_selected = idx == self.active_panel;
            let mut fill_color = p.rgba;
            if is_selected {
                fill_color[0] = fill_color[0].saturating_add(16);
                fill_color[1] = fill_color[1].saturating_add(16);
                fill_color[2] = fill_color[2].saturating_add(22);
            }
            Self::fill_rect(
                &mut buf,
                cfg.width_px,
                cfg.height_px,
                p.x,
                p.y,
                p.w,
                p.h,
                fill_color,
            );

            let border_color = if is_selected {
                palette.accent
            } else {
                palette.border
            };
            Self::draw_rect_border(
                &mut buf,
                cfg.width_px,
                cfg.height_px,
                p.x,
                p.y,
                p.w,
                p.h,
                border_thickness,
                border_color,
            );

            let title = if is_selected {
                format!("PANEL {} [ACTIVE]", idx)
            } else {
                format!("PANEL {}", idx)
            };
            let subtitle = format!("TAPS: {}", self.tap_count);
            let tx = p.x.saturating_add(pad);
            let ty = p.y.saturating_add(pad);
            Self::draw_text(
                &mut buf,
                cfg.width_px,
                cfg.height_px,
                tx,
                ty,
                &title,
                text_scale,
                text_color,
            );
            Self::draw_text(
                &mut buf,
                cfg.width_px,
                cfg.height_px,
                tx,
                ty.saturating_add(9 * text_scale),
                &subtitle,
                text_scale.saturating_sub(1).max(1),
                palette.muted,
            );
        }
        buf
    }

    pub fn handle_pointer_down(&mut self, cfg: &ViewportConfig, x: u32, y: u32) -> Vec<u8> {
        let panels = self.compute_panels(cfg);
        for (idx, p) in panels.iter().enumerate() {
            if x >= p.x && x < p.x.saturating_add(p.w) && y >= p.y && y < p.y.saturating_add(p.h) {
                self.active_panel = idx;
                self.tap_count = self.tap_count.saturating_add(1);
                break;
            }
        }
        self.render_rgba_frame(cfg)
    }
}

pub fn frame_response(
    engine: &LumexEmulatorEngine,
    cfg: &ViewportConfig,
    rgba: Vec<u8>,
) -> FrameResponse {
    let panels = engine.compute_panels(cfg);
    FrameResponse {
        width_px: cfg.width_px,
        height_px: cfg.height_px,
        rgba_base64: STANDARD.encode(&rgba),
        panels,
        active_panel: engine.active_panel,
        tap_count: engine.tap_count,
        engine: "LumexEmulatorEngine/rgba-5x7-v1",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(posture: Posture) -> ViewportConfig {
        ViewportConfig {
            width_px: 100,
            height_px: 80,
            scale: 1.0,
            safe_top_dp: 10.0,
            safe_bottom_dp: 10.0,
            posture,
            platform: PlatformStyle::Android,
            dark_mode: true,
        }
    }

    #[test]
    fn single_panel_respects_safe_area() {
        let engine = LumexEmulatorEngine::new();
        let panels = engine.compute_panels(&config(Posture::Single));
        assert_eq!(panels.len(), 1);
        assert_eq!(panels[0].y, 10);
        assert_eq!(panels[0].h, 60);
    }

    #[test]
    fn fold2_splits_width_with_gap() {
        let engine = LumexEmulatorEngine::new();
        let panels = engine.compute_panels(&config(Posture::Fold2));
        assert_eq!(panels.len(), 2);
        assert_eq!(panels[0].w, 46);
        assert_eq!(panels[1].x, 54);
        assert_eq!(panels[1].w, 46);
    }

    #[test]
    fn grid_creates_four_panels() {
        let engine = LumexEmulatorEngine::new();
        let panels = engine.compute_panels(&config(Posture::Grid));
        assert_eq!(panels.len(), 4);
    }

    #[test]
    fn tap_updates_active_panel_and_count() {
        let cfg = config(Posture::Fold2);
        let mut engine = LumexEmulatorEngine::new();
        let _ = engine.handle_pointer_down(&cfg, 70, 30);
        assert_eq!(engine.active_panel, 1);
        assert_eq!(engine.tap_count, 1);
    }

    #[test]
    fn frame_buffer_has_rgba_length() {
        let cfg = config(Posture::Single);
        let engine = LumexEmulatorEngine::new();
        let frame = engine.render_rgba_frame(&cfg);
        assert_eq!(frame.len(), (cfg.width_px * cfg.height_px * 4) as usize);
    }

    #[test]
    fn platform_palettes_are_distinct() {
        let android = LumexEmulatorEngine::palette(PlatformStyle::Android, true);
        let ios = LumexEmulatorEngine::palette(PlatformStyle::Ios, true);
        let web = LumexEmulatorEngine::palette(PlatformStyle::Web, true);
        assert_ne!(android.surface, ios.surface);
        assert_ne!(ios.surface, web.surface);
        assert_ne!(android.accent, web.accent);
    }

    #[test]
    fn platform_style_accepts_canonical_names() {
        let harmony: PlatformStyle = serde_json::from_str("\"harmonyos\"").unwrap();
        let web: PlatformStyle = serde_json::from_str("\"web\"").unwrap();
        let embedded: PlatformStyle = serde_json::from_str("\"embedded\"").unwrap();
        assert_eq!(harmony, PlatformStyle::Harmony);
        assert_eq!(web, PlatformStyle::Web);
        assert_eq!(embedded, PlatformStyle::Embedded);
    }
}
