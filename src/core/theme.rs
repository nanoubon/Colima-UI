use std::sync::Arc;

use egui::{Color32, CornerRadius, Stroke, Style, Visuals};

use crate::core::settings::AppearanceMode;

/// Shared colors for surfaces, status indicators and resource categories in both appearances.
#[derive(Debug, Clone, Copy)]
pub struct ColimaPalette {
    pub is_dark: bool,
    pub accent: Color32,
    pub accent_button: Color32,
    /// Text/icon color on `accent_button` fills.
    pub on_accent: Color32,
    pub accent_text: Color32,
    pub accent_cyan: Color32,
    pub accent_cyan_text: Color32,
    pub sidebar_selected_fill: Color32,
    pub memory_tint: Color32,
    pub memory_text: Color32,
    pub disk_tint: Color32,
    pub disk_text: Color32,

    pub hero_glow_running: Color32,
    pub hero_glow_idle: Color32,
    pub hero_glow_broken: Color32,
    pub scrim: Color32,

    pub shell_background: Color32,
    pub canvas_background: Color32,
    pub surface: Color32,
    pub surface_bottom: Color32,
    pub surface_elevated: Color32,
    pub surface_hover: Color32,
    pub surface_inset: Color32,
    /// Fill for text inputs and search fields.
    pub field_fill: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    /// Higher-contrast border for checkboxes and form input boundaries.
    pub control_border: Color32,

    pub running_dot: Color32,
    pub running_text: Color32,
    pub running_fill: Color32,
    pub stopped_dot: Color32,
    pub stopped_text: Color32,
    pub stopped_fill: Color32,
    pub warning_dot: Color32,
    pub warning_text: Color32,
    pub warning_fill: Color32,
    pub destructive: Color32,
    pub destructive_button: Color32,
    /// Text/icon color on `destructive_button` fills.
    pub on_destructive: Color32,
    pub destructive_fill: Color32,

    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    /// Label color of controls that are visible but not actionable.
    pub disabled_text: Color32,
    pub disabled_fill: Color32,
    pub disabled_border: Color32,

    pub console_background: Color32,
    pub console_header: Color32,
    pub console_border: Color32,
    pub console_line_number: Color32,
    pub console_title_text: Color32,
    pub console_muted_text: Color32,
    pub console_error_text: Color32,
    pub console_warn_text: Color32,
    pub console_info_text: Color32,
    pub console_body_text: Color32,
}

impl ColimaPalette {
    pub fn dark() -> Self {
        Self {
            is_dark: true,
            accent: Color32::from_rgb(0x5C, 0xBF, 0xFF),
            accent_button: Color32::from_rgb(0xA6, 0xF3, 0xE8),
            on_accent: Color32::from_rgb(0x10, 0x21, 0x23),
            accent_text: Color32::from_rgb(0x9D, 0xDA, 0xFF),
            accent_cyan: Color32::from_rgb(0x72, 0xED, 0xDA),
            accent_cyan_text: Color32::from_rgb(0xA0, 0xF4, 0xE8),
            sidebar_selected_fill: Color32::from_rgba_unmultiplied(0x39, 0x44, 0x4C, 245),
            memory_tint: Color32::from_rgb(0x7D, 0xE8, 0xBE),
            memory_text: Color32::from_rgb(0xA2, 0xF1, 0xD4),
            disk_tint: Color32::from_rgb(0xFF, 0xB2, 0x96),
            disk_text: Color32::from_rgb(0xFF, 0xD2, 0xC1),
            hero_glow_running: Color32::from_rgba_unmultiplied(0x30, 0xD1, 0x58, 26),
            hero_glow_idle: Color32::from_rgba_unmultiplied(0x4C, 0xEB, 0xD8, 38),
            hero_glow_broken: Color32::from_rgba_unmultiplied(0xFF, 0x45, 0x3A, 24),
            scrim: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 150),
            shell_background: Color32::from_rgb(0x1E, 0x23, 0x28),
            canvas_background: Color32::from_rgb(0x16, 0x19, 0x1D),
            surface: Color32::from_rgb(0x26, 0x2C, 0x32),
            surface_bottom: Color32::from_rgb(0x21, 0x26, 0x29),
            surface_elevated: Color32::from_rgb(0x30, 0x35, 0x3A),
            surface_hover: Color32::from_rgb(0x38, 0x43, 0x4B),
            surface_inset: Color32::from_rgb(0x33, 0x39, 0x3F),
            field_fill: Color32::from_rgb(0x1D, 0x21, 0x26),
            border: Color32::from_rgb(0x3B, 0x43, 0x4A),
            border_strong: Color32::from_rgb(0x51, 0x5D, 0x65),
            control_border: Color32::from_rgb(0x85, 0x93, 0x9F),
            running_dot: Color32::from_rgb(0x59, 0xF1, 0xC3),
            running_text: Color32::from_rgb(0xAD, 0xFF, 0xE3),
            running_fill: Color32::from_rgb(0x19, 0x42, 0x39),
            stopped_dot: Color32::from_rgb(0xFF, 0xB5, 0x99),
            stopped_text: Color32::from_rgb(0xFF, 0xD6, 0xC5),
            stopped_fill: Color32::from_rgb(0x48, 0x31, 0x2B),
            warning_dot: Color32::from_rgb(0xFF, 0xD4, 0x58),
            warning_text: Color32::from_rgb(0xFF, 0xE2, 0x99),
            warning_fill: Color32::from_rgb(0x41, 0x39, 0x1E),
            destructive: Color32::from_rgb(0xFF, 0xB6, 0xA7),
            destructive_button: Color32::from_rgb(0xBD, 0x38, 0x2C),
            on_destructive: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            destructive_fill: Color32::from_rgb(0x49, 0x30, 0x2E),
            text_primary: Color32::from_rgb(0xF7, 0xFA, 0xF9),
            text_secondary: Color32::from_rgb(0xC9, 0xD1, 0xD4),
            text_muted: Color32::from_rgb(0xAC, 0xB9, 0xBF),
            disabled_text: Color32::from_rgb(0xAB, 0xB7, 0xBC),
            disabled_fill: Color32::from_rgb(0x32, 0x39, 0x3E),
            disabled_border: Color32::from_rgb(0x41, 0x4B, 0x50),
            console_background: Color32::from_rgb(0x20, 0x25, 0x29),
            console_header: Color32::from_rgb(0x29, 0x2F, 0x34),
            console_border: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 18),
            console_line_number: Color32::from_rgb(0xA1, 0xB2, 0xB8),
            console_title_text: Color32::from_rgb(0xF5, 0xFA, 0xFA),
            console_muted_text: Color32::from_rgb(0xAB, 0xBE, 0xC4),
            console_error_text: Color32::from_rgb(0xFF, 0xAB, 0x99),
            console_warn_text: Color32::from_rgb(0xFF, 0xDA, 0x81),
            console_info_text: Color32::from_rgb(0x7B, 0xD8, 0xFF),
            console_body_text: Color32::from_rgb(0xE1, 0xE8, 0xEB),
        }
    }

    pub fn light() -> Self {
        Self {
            is_dark: false,
            accent: Color32::from_rgb(0x26, 0x9D, 0xE7),
            accent_button: Color32::from_rgb(0x12, 0x19, 0x1C),
            on_accent: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            accent_text: Color32::from_rgb(0x06, 0x5B, 0x83),
            accent_cyan: Color32::from_rgb(0x1E, 0xBC, 0xAC),
            accent_cyan_text: Color32::from_rgb(0x00, 0x5E, 0x55),
            sidebar_selected_fill: Color32::from_rgba_unmultiplied(0xF7, 0xFA, 0xFB, 225),
            memory_tint: Color32::from_rgb(0x26, 0xB9, 0x94),
            memory_text: Color32::from_rgb(0x00, 0x63, 0x4A),
            disk_tint: Color32::from_rgb(0xF5, 0x94, 0x6B),
            disk_text: Color32::from_rgb(0x8C, 0x3C, 0x20),
            hero_glow_running: Color32::from_rgba_unmultiplied(0x34, 0xC7, 0x59, 24),
            hero_glow_idle: Color32::from_rgba_unmultiplied(0x62, 0xEB, 0xDB, 105),
            hero_glow_broken: Color32::from_rgba_unmultiplied(0xFF, 0x3B, 0x30, 20),
            scrim: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 120),
            shell_background: Color32::from_rgb(0xF3, 0xF4, 0xF4),
            canvas_background: Color32::from_rgb(0xEC, 0xED, 0xED),
            surface: Color32::from_rgb(0xFB, 0xFB, 0xFB),
            surface_bottom: Color32::from_rgb(0xF1, 0xF2, 0xF2),
            surface_elevated: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_hover: Color32::from_rgb(0xE2, 0xE9, 0xEC),
            surface_inset: Color32::from_rgb(0xEF, 0xF0, 0xF0),
            field_fill: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            border: Color32::from_rgb(0xDF, 0xE3, 0xE4),
            border_strong: Color32::from_rgb(0xCD, 0xD3, 0xD5),
            control_border: Color32::from_rgb(0x85, 0x90, 0x95),
            running_dot: Color32::from_rgb(0x06, 0xA8, 0x7B),
            running_text: Color32::from_rgb(0x00, 0x56, 0x44),
            running_fill: Color32::from_rgb(0xBC, 0xF9, 0xE7),
            stopped_dot: Color32::from_rgb(0xED, 0x79, 0x5D),
            stopped_text: Color32::from_rgb(0x81, 0x3E, 0x2B),
            stopped_fill: Color32::from_rgb(0xFF, 0xE0, 0xD3),
            warning_dot: Color32::from_rgb(0xD2, 0x8C, 0x05),
            warning_text: Color32::from_rgb(0x72, 0x46, 0x00),
            warning_fill: Color32::from_rgb(0xFF, 0xF0, 0xB4),
            destructive: Color32::from_rgb(0xA5, 0x27, 0x21),
            destructive_button: Color32::from_rgb(0xBF, 0x38, 0x29),
            on_destructive: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            destructive_fill: Color32::from_rgb(0xFF, 0xE4, 0xDE),
            text_primary: Color32::from_rgb(0x12, 0x17, 0x1A),
            text_secondary: Color32::from_rgb(0x44, 0x4D, 0x52),
            text_muted: Color32::from_rgb(0x59, 0x62, 0x68),
            disabled_text: Color32::from_rgb(0x5A, 0x64, 0x69),
            disabled_fill: Color32::from_rgb(0xEA, 0xED, 0xEE),
            disabled_border: Color32::from_rgb(0xDA, 0xE1, 0xE3),
            console_background: Color32::from_rgb(0xF8, 0xFA, 0xFA),
            console_header: Color32::from_rgb(0xEE, 0xF2, 0xF3),
            console_border: Color32::WHITE,
            console_line_number: Color32::from_rgb(0x5D, 0x68, 0x6D),
            console_title_text: Color32::from_rgb(0x12, 0x17, 0x1A),
            console_muted_text: Color32::from_rgb(0x53, 0x61, 0x68),
            console_error_text: Color32::from_rgb(0xAB, 0x35, 0x21),
            console_warn_text: Color32::from_rgb(0x77, 0x43, 0x00),
            console_info_text: Color32::from_rgb(0x07, 0x5F, 0x83),
            console_body_text: Color32::from_rgb(0x26, 0x33, 0x38),
        }
    }

    pub fn for_mode(ctx: &egui::Context, mode: AppearanceMode) -> Self {
        let dark = match mode {
            AppearanceMode::Dark => true,
            AppearanceMode::Light => false,
            AppearanceMode::System => ctx.theme() == egui::Theme::Dark,
        };
        if dark { Self::dark() } else { Self::light() }
    }

    /// Use opaque fills so the same category stays legible on every surface.
    pub fn tinted_surface(&self, tint: Color32) -> Color32 {
        self.surface.lerp_to_gamma(tint, if self.is_dark { 0.16 } else { 0.14 })
    }

    pub fn glass(&self) -> Color32 {
        if self.is_dark {
            Color32::from_rgba_unmultiplied(39, 47, 54, 216)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 201)
        }
    }

    pub fn glass_edge(&self) -> Color32 {
        Color32::from_white_alpha(if self.is_dark { 30 } else { 218 })
    }

    /// Sample the header in normalized coordinates. Keep the title band dark
    /// and fade the lower edge into the page, including at narrow widths.
    pub fn sky_color(&self, x: f32, y: f32) -> Color32 {
        let (sky, horizon, mint, sunlight) = if self.is_dark {
            (
                Color32::from_rgb(16, 47, 78), Color32::from_rgb(38, 112, 165),
                Color32::from_rgb(37, 135, 136), Color32::from_rgb(198, 145, 88),
            )
        } else {
            (
                Color32::from_rgb(19, 84, 131), Color32::from_rgb(65, 166, 242),
                Color32::from_rgb(164, 236, 227), Color32::from_rgb(255, 222, 128),
            )
        };
        let smooth = |t: f32| {
            let t = t.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let glow = |cx, cy, w, h| {
            let dx: f32 = (x - cx) / w;
            let dy: f32 = (y - cy) / h;
            (-dx * dx - dy * dy).exp()
        };
        let mist = smooth((y - 0.42) / 0.58);
        let light = smooth((y - 0.12) / 0.32);
        let warm = glow(0.34, 0.25, 0.105, 0.23) * light;
        let haze = glow(0.78, 0.36, 0.13, 0.055) + glow(0.68, 0.39, 0.10, 0.085);
        sky.lerp_to_gamma(horizon, smooth(y / 0.59))
            .lerp_to_gamma(mint, glow(0.14, 0.57, 0.37, 0.33) * light)
            .lerp_to_gamma(sunlight, warm)
            .lerp_to_gamma(self.surface, haze * 0.23)
            .lerp_to_gamma(self.canvas_background, mist)
    }

    /// Maps semantic tint colors to WCAG 2.1 AA-verified `(fill, text_color, border)` triples.
    /// Chips are flat (border == fill), matching the design.
    pub fn chip_colors(&self, tint: Option<Color32>) -> (Color32, Color32, Color32) {
        let (fill, text) = match tint {
            Some(t) if t == self.running_dot => (self.running_fill, self.running_text),
            Some(t) if t == self.warning_dot => (self.warning_fill, self.warning_text),
            Some(t) if t == self.stopped_dot => (self.stopped_fill, self.stopped_text),
            Some(t) if t == self.destructive => (self.destructive_fill, self.destructive),
            Some(t) if t == self.accent => (self.tinted_surface(t), self.accent_text),
            Some(t) if t == self.accent_cyan => (self.tinted_surface(t), self.accent_cyan_text),
            Some(t) if t == self.memory_tint => (self.tinted_surface(t), self.memory_text),
            Some(t) if t == self.disk_tint => (self.tinted_surface(t), self.disk_text),
            _ => (self.surface_inset, self.text_secondary),
        };
        (fill, text, fill)
    }

    /// Soft shadow below the white rim of a raised card.
    pub fn card_shadow(&self) -> egui::Shadow {
        egui::Shadow {
            offset: [0, 5],
            blur: 16,
            spread: 0,
            color: if self.is_dark {
                Color32::from_rgba_unmultiplied(0, 0, 0, 52)
            } else {
                Color32::from_rgba_unmultiplied(36, 47, 57, 18)
            },
        }
    }

    /// Deeper shadow for floating surfaces: sheets, popovers and menus.
    pub fn floating_shadow(&self) -> egui::Shadow {
        egui::Shadow {
            offset: [0, 10],
            blur: 32,
            spread: 0,
            color: if self.is_dark {
                Color32::from_rgba_unmultiplied(0, 0, 0, 130)
            } else {
                Color32::from_rgba_unmultiplied(0, 0, 0, 40)
            },
        }
    }
}

pub struct ColimaMetrics;

impl ColimaMetrics {
    // 8pt spacing grid.
    pub const CARD_RADIUS: u8 = 22;
    pub const WINDOW_RADIUS: u8 = 18;
    pub const CONTROL_RADIUS: u8 = 15;
    pub const TILE_RADIUS: u8 = 16;
    pub const PILL_RADIUS: u8 = 14;
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 20.0;
    pub const PAGE_MARGIN_X: f32 = 28.0;
    pub const PAGE_MARGIN_TOP: f32 = 20.0;
    pub const CARD_PADDING: f32 = 20.0;
    pub const SECTION_GAP: f32 = 16.0;
    pub const CONTROL_HEIGHT: f32 = 30.0;
}

const SF_PRO_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const SUKHUMVIT_PATH: &str = "/System/Library/Fonts/Supplemental/SukhumvitSet.ttc";
const SF_MONO_PATH: &str = "/System/Library/Fonts/SFNSMono.ttf";

/// Font weights of the UI typeface. SF Pro is the primary face; Sukhumvit Set supplies Thai
/// glyphs as a fallback. Each maps to an egui font family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weight {
    Regular,
    Medium,
    SemiBold,
    Bold,
}

impl Weight {
    const ALL: [Weight; 4] = [Weight::Regular, Weight::Medium, Weight::SemiBold, Weight::Bold];

    /// Face index inside the Sukhumvit Set collection (0 Thin, 1 Light, 2 Text, 3 Medium,
    /// 4 SemiBold, 5 Bold).
    fn face(self) -> u32 {
        match self {
            Weight::Regular => 2,
            Weight::Medium => 3,
            Weight::SemiBold => 4,
            Weight::Bold => 5,
        }
    }

    /// Weight axis value for the SF Pro variable font.
    fn wght(self) -> f32 {
        match self {
            Weight::Regular => 400.0,
            Weight::Medium => 500.0,
            Weight::SemiBold => 600.0,
            Weight::Bold => 700.0,
        }
    }

    pub fn sf_name(self) -> &'static str {
        match self {
            Weight::Regular => "sf-pro",
            Weight::Medium => "sf-pro-medium",
            Weight::SemiBold => "sf-pro-semibold",
            Weight::Bold => "sf-pro-bold",
        }
    }

    fn sukhumvit_name(self) -> &'static str {
        match self {
            Weight::Regular => "sukhumvit",
            Weight::Medium => "sukhumvit-medium",
            Weight::SemiBold => "sukhumvit-semibold",
            Weight::Bold => "sukhumvit-bold",
        }
    }

    pub fn family(self) -> egui::FontFamily {
        match self {
            Weight::Regular => egui::FontFamily::Proportional,
            Weight::Medium => egui::FontFamily::Name("medium".into()),
            Weight::SemiBold => egui::FontFamily::Name("semibold".into()),
            Weight::Bold => egui::FontFamily::Name("bold".into()),
        }
    }
}

/// Font family for headings: SF Pro Bold, or the default proportional fonts if it is missing.
pub fn bold_family() -> egui::FontFamily {
    Weight::Bold.family()
}

/// Font family for emphasized code text (values, commands): SF Mono at weight 600.
pub fn mono_semibold_family() -> egui::FontFamily {
    egui::FontFamily::Name("mono-semibold".into())
}

/// egui sizes text rows from a face's `hhea` metrics. Sukhumvit Set's are 1.587em tall (room for
/// stacked Thai marks); the design uses the typographic metrics (~1.18em, what browsers lay out).
/// Rewrite every face's `hhea` ascent/descent/gap in place to the OS/2 typo values.
fn use_typo_line_height(ttc: &mut [u8]) {
    let be16 = |b: &[u8], at: usize| u16::from_be_bytes([b[at], b[at + 1]]);
    let be32 = |b: &[u8], at: usize| u32::from_be_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]) as usize;
    if ttc.len() < 12 || &ttc[..4] != b"ttcf" {
        return;
    }
    for face in 0..be32(ttc, 8) {
        let dir = be32(ttc, 12 + 4 * face);
        let (mut hhea, mut os2) = (None, None);
        for t in 0..be16(ttc, dir + 4) as usize {
            let rec = dir + 12 + 16 * t;
            match &ttc[rec..rec + 4] {
                b"hhea" => hhea = Some(be32(ttc, rec + 8)),
                b"OS/2" => os2 = Some(be32(ttc, rec + 8)),
                _ => {}
            }
        }
        let (Some(hhea), Some(os2)) = (hhea, os2) else { continue };
        let (asc, desc, gap) = (be16(ttc, os2 + 68), be16(ttc, os2 + 70), be16(ttc, os2 + 72));
        // Fold the line gap into ascent/descent so the extra space is split above and below.
        let half_gap = (gap as i16) / 2;
        let asc = (asc as i16).saturating_add(half_gap);
        let desc = (desc as i16).saturating_sub(half_gap);
        ttc[hhea + 4..hhea + 6].copy_from_slice(&asc.to_be_bytes());
        ttc[hhea + 6..hhea + 8].copy_from_slice(&desc.to_be_bytes());
        ttc[hhea + 8..hhea + 10].copy_from_slice(&0i16.to_be_bytes());
    }
}

/// SF Pro (all weights) for UI text, Sukhumvit Set for Thai glyphs, and SF Mono for code; all
/// loaded from macOS at runtime (Apple's fonts are not ours to bundle). Missing files keep
/// egui's default fonts.
pub fn font_definitions() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    let default_proportional = fonts.families[&egui::FontFamily::Proportional].clone();
    // Every weight family must exist: egui panics when text uses an unregistered family.
    for weight in Weight::ALL {
        fonts.families.entry(weight.family()).or_insert_with(|| default_proportional.clone());
    }

    let mut sf_loaded = false;
    match std::fs::read(SF_PRO_PATH) {
        Ok(bytes) => {
            let blob: egui::epaint::text::Blob = Arc::new(bytes);
            for weight in Weight::ALL {
                // SF Pro is a variable font: pin the weight axis per face.
                let tweak = egui::FontTweak {
                    coords: egui::epaint::text::VariationCoords::new([("wght", weight.wght())]),
                    ..Default::default()
                };
                fonts.font_data.insert(
                    weight.sf_name().into(),
                    Arc::new(egui::FontData::from_blob(blob.clone(), 0).tweak(tweak)),
                );
                if let Some(list) = fonts.families.get_mut(&weight.family()) {
                    list.insert(0, weight.sf_name().into());
                }
            }
            sf_loaded = true;
        }
        Err(_) => tracing::warn!("SF Pro not found at {SF_PRO_PATH}; using default fonts"),
    }

    match std::fs::read(SUKHUMVIT_PATH) {
        Ok(mut bytes) => {
            use_typo_line_height(&mut bytes);
            let blob: egui::epaint::text::Blob = Arc::new(bytes);
            for weight in Weight::ALL {
                fonts.font_data.insert(
                    weight.sukhumvit_name().into(),
                    Arc::new(egui::FontData::from_blob(blob.clone(), weight.face())),
                );
                if let Some(list) = fonts.families.get_mut(&weight.family()) {
                    // After SF Pro when present, first otherwise: Thai-only fallback.
                    list.insert(usize::from(sf_loaded), weight.sukhumvit_name().into());
                }
            }
            // Thai glyphs inside code text.
            if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                list.push(Weight::Regular.sukhumvit_name().into());
            }
        }
        Err(_) => tracing::warn!("Sukhumvit Set not found at {SUKHUMVIT_PATH}; Thai glyphs may be missing"),
    }

    match std::fs::read(SF_MONO_PATH) {
        Ok(bytes) => {
            let blob: egui::epaint::text::Blob = Arc::new(bytes);
            // SF Mono is a variable font: pin the weight axis for the semibold instance.
            let semibold = egui::FontTweak {
                coords: egui::epaint::text::VariationCoords::new([("wght", 600.0)]),
                ..Default::default()
            };
            fonts.font_data.insert("sf-mono".into(), Arc::new(egui::FontData::from_blob(blob.clone(), 0)));
            fonts.font_data.insert(
                "sf-mono-semibold".into(),
                Arc::new(egui::FontData::from_blob(blob, 0).tweak(semibold)),
            );
            if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                list.insert(0, "sf-mono".into());
            }
        }
        Err(_) => tracing::warn!("SF Mono not found at {SF_MONO_PATH}; using default monospace"),
    }
    let mut mono_semibold = fonts.families[&egui::FontFamily::Monospace].clone();
    if mono_semibold.first().is_some_and(|f| f == "sf-mono") {
        mono_semibold[0] = "sf-mono-semibold".into();
    }
    fonts.families.insert(mono_semibold_family(), mono_semibold);
    fonts
}

pub fn apply_theme(ctx: &egui::Context, mode: AppearanceMode) -> ColimaPalette {
    let palette = ColimaPalette::for_mode(ctx, mode);
    let mut visuals = if palette.is_dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.panel_fill = palette.canvas_background;
    visuals.window_fill = palette.surface_elevated;
    visuals.faint_bg_color = palette.surface_inset;
    visuals.extreme_bg_color = palette.field_fill;
    visuals.override_text_color = Some(palette.text_primary);
    visuals.hyperlink_color = palette.accent_text;
    visuals.selection.bg_fill = palette.accent.gamma_multiply(0.3);
    visuals.selection.stroke = Stroke::new(1.5, palette.accent);

    visuals.widgets.noninteractive.bg_fill = palette.surface;
    visuals.widgets.noninteractive.weak_bg_fill = palette.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.text_muted);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(ColimaMetrics::CONTROL_RADIUS);

    visuals.widgets.inactive.bg_fill = palette.field_fill;
    visuals.widgets.inactive.weak_bg_fill = palette.surface_inset;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, palette.border_strong);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, palette.text_primary);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(ColimaMetrics::CONTROL_RADIUS);

    visuals.widgets.hovered.bg_fill = palette.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = palette.surface_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, palette.control_border);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, palette.text_primary);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(ColimaMetrics::CONTROL_RADIUS);

    visuals.widgets.active.bg_fill = palette.accent.gamma_multiply(0.18);
    visuals.widgets.active.weak_bg_fill = palette.accent.gamma_multiply(0.18);
    visuals.widgets.active.bg_stroke = Stroke::new(1.5, palette.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, palette.text_primary);
    visuals.widgets.active.corner_radius = CornerRadius::same(ColimaMetrics::CONTROL_RADIUS);

    visuals.window_corner_radius = CornerRadius::same(ColimaMetrics::WINDOW_RADIUS);
    visuals.window_stroke = Stroke::new(1.0, palette.border_strong);
    visuals.window_shadow = palette.floating_shadow();
    visuals.popup_shadow = palette.card_shadow();

    let mut style = Style {
        visuals,
        ..Style::default()
    };
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 4.0);
    style.spacing.interact_size.y = ColimaMetrics::CONTROL_HEIGHT;
    // macOS-native type scale; call sites override weight/size where the design does.
    style.text_styles = [
        (egui::TextStyle::Small, egui::FontId::proportional(11.0)),
        (egui::TextStyle::Body, egui::FontId::proportional(13.0)),
        (egui::TextStyle::Button, egui::FontId::new(13.0, Weight::Medium.family())),
        (egui::TextStyle::Heading, egui::FontId::new(26.0, Weight::Bold.family())),
        (egui::TextStyle::Monospace, egui::FontId::monospace(12.0)),
    ]
    .into();
    let theme_pref = match mode {
        AppearanceMode::Dark => egui::ThemePreference::Dark,
        AppearanceMode::Light => egui::ThemePreference::Light,
        AppearanceMode::System => egui::ThemePreference::System,
    };
    ctx.set_theme(theme_pref);
    ctx.set_global_style(style);

    palette
}
