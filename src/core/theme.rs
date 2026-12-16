use std::sync::Arc;

use egui::{Color32, CornerRadius, Stroke, Style, Visuals};

use crate::core::settings::AppearanceMode;

/// Light/Dark design tokens. macOS-native neutrals: system grays, white cards, system blue accent.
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
            accent: Color32::from_rgb(0x0A, 0x84, 0xFF),
            accent_button: Color32::from_rgb(0x0A, 0x6F, 0xDB),
            on_accent: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            accent_text: Color32::from_rgb(0x64, 0xB5, 0xFF),
            accent_cyan: Color32::from_rgb(0x5A, 0xA7, 0xFF),
            accent_cyan_text: Color32::from_rgb(0x9C, 0xCB, 0xFF),
            sidebar_selected_fill: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 18),
            memory_tint: Color32::from_rgb(0x5A, 0xA7, 0xFF),
            memory_text: Color32::from_rgb(0x9C, 0xCB, 0xFF),
            disk_tint: Color32::from_rgb(0x7D, 0x7A, 0xFF),
            disk_text: Color32::from_rgb(0xB6, 0xB4, 0xFF),
            hero_glow_running: Color32::from_rgba_unmultiplied(0x30, 0xD1, 0x58, 26),
            hero_glow_idle: Color32::from_rgba_unmultiplied(0x0A, 0x84, 0xFF, 24),
            hero_glow_broken: Color32::from_rgba_unmultiplied(0xFF, 0x45, 0x3A, 24),
            scrim: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 150),
            shell_background: Color32::from_rgb(0x22, 0x22, 0x24),
            canvas_background: Color32::from_rgb(0x1A, 0x1A, 0x1C),
            surface: Color32::from_rgb(0x26, 0x26, 0x28),
            surface_bottom: Color32::from_rgb(0x1A, 0x1A, 0x1C),
            surface_elevated: Color32::from_rgb(0x2C, 0x2C, 0x2E),
            surface_hover: Color32::from_rgb(0x3A, 0x3A, 0x3C),
            surface_inset: Color32::from_rgb(0x31, 0x31, 0x33),
            field_fill: Color32::from_rgb(0x1C, 0x1C, 0x1E),
            border: Color32::from_rgb(0x38, 0x38, 0x3A),
            border_strong: Color32::from_rgb(0x48, 0x48, 0x4A),
            control_border: Color32::from_rgb(0x63, 0x63, 0x66),
            running_dot: Color32::from_rgb(0x30, 0xD1, 0x58),
            running_text: Color32::from_rgb(0x8B, 0xE3, 0xAE),
            running_fill: Color32::from_rgb(0x12, 0x35, 0x1F),
            stopped_dot: Color32::from_rgb(0x8E, 0x8E, 0x93),
            stopped_text: Color32::from_rgb(0xD1, 0xD1, 0xD6),
            stopped_fill: Color32::from_rgb(0x3A, 0x3A, 0x3C),
            warning_dot: Color32::from_rgb(0xFF, 0xD6, 0x0A),
            warning_text: Color32::from_rgb(0xFF, 0xD6, 0x8A),
            warning_fill: Color32::from_rgb(0x3B, 0x2C, 0x00),
            destructive: Color32::from_rgb(0xFF, 0x8A, 0x80),
            destructive_button: Color32::from_rgb(0xC4, 0x34, 0x2B),
            on_destructive: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            destructive_fill: Color32::from_rgb(0x46, 0x17, 0x14),
            text_primary: Color32::from_rgb(0xF2, 0xF2, 0xF4),
            text_secondary: Color32::from_rgb(0xC7, 0xC7, 0xCC),
            text_muted: Color32::from_rgb(0xA0, 0xA0, 0xA6),
            disabled_text: Color32::from_rgb(0xA5, 0xA5, 0xAA),
            disabled_fill: Color32::from_rgb(0x33, 0x33, 0x36),
            disabled_border: Color32::from_rgb(0x48, 0x48, 0x4A),
            console_background: Color32::from_rgb(0x14, 0x14, 0x16),
            console_header: Color32::from_rgb(0x14, 0x14, 0x16),
            console_border: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 18),
            console_line_number: Color32::from_rgb(0x8E, 0x8E, 0x93),
            console_title_text: Color32::from_rgb(0xF5, 0xF5, 0xF7),
            console_muted_text: Color32::from_rgb(0xB8, 0xB8, 0xBE),
            console_error_text: Color32::from_rgb(0xFF, 0x8A, 0x80),
            console_warn_text: Color32::from_rgb(0xFF, 0xD6, 0x0A),
            console_info_text: Color32::from_rgb(0x7A, 0xB8, 0xFF),
            console_body_text: Color32::from_rgb(0xF5, 0xF5, 0xF7),
        }
    }

    pub fn light() -> Self {
        Self {
            is_dark: false,
            accent: Color32::from_rgb(0x00, 0x7A, 0xFF),
            accent_button: Color32::from_rgb(0x00, 0x71, 0xE3),
            on_accent: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            accent_text: Color32::from_rgb(0x00, 0x66, 0xCC),
            accent_cyan: Color32::from_rgb(0x2F, 0x7F, 0xE0),
            accent_cyan_text: Color32::from_rgb(0x00, 0x57, 0xB8),
            sidebar_selected_fill: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 16),
            memory_tint: Color32::from_rgb(0x2F, 0x7F, 0xE0),
            memory_text: Color32::from_rgb(0x00, 0x66, 0xCC),
            disk_tint: Color32::from_rgb(0x58, 0x56, 0xD6),
            disk_text: Color32::from_rgb(0x4A, 0x47, 0xC4),
            hero_glow_running: Color32::from_rgba_unmultiplied(0x34, 0xC7, 0x59, 24),
            hero_glow_idle: Color32::from_rgba_unmultiplied(0x00, 0x7A, 0xFF, 20),
            hero_glow_broken: Color32::from_rgba_unmultiplied(0xFF, 0x3B, 0x30, 20),
            scrim: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 120),
            shell_background: Color32::from_rgb(0xEC, 0xEC, 0xEE),
            canvas_background: Color32::from_rgb(0xF5, 0xF5, 0xF7),
            surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_bottom: Color32::from_rgb(0xFA, 0xFA, 0xFC),
            surface_elevated: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_hover: Color32::from_rgb(0xF0, 0xF0, 0xF3),
            surface_inset: Color32::from_rgb(0xF2, 0xF2, 0xF4),
            field_fill: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            border: Color32::from_rgb(0xE5, 0xE5, 0xEA),
            border_strong: Color32::from_rgb(0xD1, 0xD1, 0xD6),
            control_border: Color32::from_rgb(0x8E, 0x8E, 0x93),
            running_dot: Color32::from_rgb(0x34, 0xA8, 0x53),
            running_text: Color32::from_rgb(0x1E, 0x7B, 0x3C),
            running_fill: Color32::from_rgb(0xE4, 0xF6, 0xE9),
            stopped_dot: Color32::from_rgb(0x8E, 0x8E, 0x93),
            stopped_text: Color32::from_rgb(0x48, 0x48, 0x4A),
            stopped_fill: Color32::from_rgb(0xED, 0xED, 0xEF),
            warning_dot: Color32::from_rgb(0xC7, 0x77, 0x00),
            warning_text: Color32::from_rgb(0x8A, 0x52, 0x00),
            warning_fill: Color32::from_rgb(0xFF, 0xF3, 0xDC),
            destructive: Color32::from_rgb(0xD7, 0x00, 0x15),
            destructive_button: Color32::from_rgb(0xD7, 0x00, 0x15),
            on_destructive: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            destructive_fill: Color32::from_rgb(0xFB, 0xE9, 0xE8),
            text_primary: Color32::from_rgb(0x1D, 0x1D, 0x1F),
            text_secondary: Color32::from_rgb(0x4A, 0x4A, 0x4F),
            text_muted: Color32::from_rgb(0x69, 0x69, 0x6E),
            disabled_text: Color32::from_rgb(0x63, 0x63, 0x66),
            disabled_fill: Color32::from_rgb(0xE9, 0xE9, 0xEB),
            disabled_border: Color32::from_rgb(0xD1, 0xD1, 0xD6),
            console_background: Color32::from_rgb(0x23, 0x23, 0x26),
            console_header: Color32::from_rgb(0x23, 0x23, 0x26),
            console_border: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 20),
            console_line_number: Color32::from_rgb(0x98, 0x98, 0x9D),
            console_title_text: Color32::from_rgb(0xF5, 0xF5, 0xF7),
            console_muted_text: Color32::from_rgb(0xC7, 0xC7, 0xCC),
            console_error_text: Color32::from_rgb(0xFF, 0x8A, 0x80),
            console_warn_text: Color32::from_rgb(0xFF, 0xD6, 0x0A),
            console_info_text: Color32::from_rgb(0x7A, 0xB8, 0xFF),
            console_body_text: Color32::from_rgb(0xF5, 0xF5, 0xF7),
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

    /// Maps semantic tint colors to WCAG 2.1 AA-verified `(fill, text_color, border)` triples.
    /// Chips are flat (border == fill), matching the design.
    pub fn chip_colors(&self, tint: Option<Color32>) -> (Color32, Color32, Color32) {
        let (fill, text) = match tint {
            Some(t) if t == self.running_dot => (self.running_fill, self.running_text),
            Some(t) if t == self.warning_dot => (self.warning_fill, self.warning_text),
            Some(t) if t == self.stopped_dot => (self.stopped_fill, self.stopped_text),
            Some(t) if t == self.destructive => (self.destructive_fill, self.destructive),
            Some(t) if t == self.accent || t == self.accent_cyan || t == self.memory_tint || t == self.disk_tint => {
                (self.surface_inset, self.accent_text)
            }
            _ => (self.surface_inset, self.text_secondary),
        };
        (fill, text, fill)
    }

    /// Soft drop shadow for cards: barely visible, keeps content on top of the canvas.
    pub fn card_shadow(&self) -> egui::Shadow {
        egui::Shadow {
            offset: [0, 1],
            blur: 4,
            spread: 0,
            color: if self.is_dark {
                Color32::from_rgba_unmultiplied(0, 0, 0, 90)
            } else {
                Color32::from_rgba_unmultiplied(0, 0, 0, 18)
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
    pub const CARD_RADIUS: u8 = 14;
    pub const WINDOW_RADIUS: u8 = 18;
    pub const CONTROL_RADIUS: u8 = 10;
    pub const TILE_RADIUS: u8 = 10;
    pub const PILL_RADIUS: u8 = 6;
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
