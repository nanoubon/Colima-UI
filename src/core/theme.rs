use std::sync::Arc;

use egui::{Color32, CornerRadius, Stroke, Style, Visuals};

use crate::core::settings::AppearanceMode;

/// Light/Dark design tokens. Light values are sampled from design-system/colima-ui/pages/overview-mockup.png.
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
            accent: Color32::from_rgb(0xA8, 0xC8, 0xFA),
            accent_button: Color32::from_rgb(0xA8, 0xC8, 0xFA),
            on_accent: Color32::from_rgb(0x0B, 0x2E, 0x57),
            accent_text: Color32::from_rgb(0xA8, 0xC8, 0xFA),
            accent_cyan: Color32::from_rgb(0x8D, 0xB5, 0xE8),
            accent_cyan_text: Color32::from_rgb(0xD4, 0xE3, 0xFF),
            sidebar_selected_fill: Color32::TRANSPARENT,
            memory_tint: Color32::from_rgb(0x8D, 0xB5, 0xE8),
            memory_text: Color32::from_rgb(0xD4, 0xE3, 0xFF),
            disk_tint: Color32::from_rgb(0x8D, 0xB5, 0xE8),
            disk_text: Color32::from_rgb(0xD4, 0xE3, 0xFF),
            hero_glow_running: Color32::from_rgba_unmultiplied(0x7A, 0xD9, 0xA6, 30),
            hero_glow_idle: Color32::from_rgba_unmultiplied(0xA8, 0xC8, 0xFA, 26),
            hero_glow_broken: Color32::from_rgba_unmultiplied(0xFF, 0xB4, 0xAB, 26),
            scrim: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 150),
            shell_background: Color32::from_rgb(0x1A, 0x1C, 0x23),
            canvas_background: Color32::from_rgb(0x12, 0x13, 0x18),
            surface: Color32::from_rgb(0x1E, 0x20, 0x29),
            surface_bottom: Color32::from_rgb(0x12, 0x13, 0x18),
            surface_elevated: Color32::from_rgb(0x24, 0x26, 0x2F),
            surface_hover: Color32::from_rgb(0x2E, 0x31, 0x40),
            surface_inset: Color32::from_rgb(0x28, 0x2A, 0x35),
            border: Color32::from_rgb(0x2E, 0x30, 0x39),
            border_strong: Color32::from_rgb(0x4A, 0x4D, 0x57),
            control_border: Color32::from_rgb(0x63, 0x68, 0x78),
            running_dot: Color32::from_rgb(0x7A, 0xD9, 0xA6),
            running_text: Color32::from_rgb(0xA6, 0xF2, 0xC7),
            running_fill: Color32::from_rgb(0x1E, 0x44, 0x33),
            stopped_dot: Color32::from_rgb(0x8D, 0x91, 0x99),
            stopped_text: Color32::from_rgb(0xC3, 0xC6, 0xCF),
            stopped_fill: Color32::from_rgb(0x2E, 0x31, 0x40),
            warning_dot: Color32::from_rgb(0xF5, 0xC2, 0x6B),
            warning_text: Color32::from_rgb(0xFF, 0xDE, 0xA6),
            warning_fill: Color32::from_rgb(0x47, 0x35, 0x00),
            destructive: Color32::from_rgb(0xFF, 0xB4, 0xAB),
            destructive_button: Color32::from_rgb(0xB3, 0x26, 0x1E),
            on_destructive: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            destructive_fill: Color32::from_rgb(0x5C, 0x14, 0x10),
            text_primary: Color32::from_rgb(0xE3, 0xE2, 0xE9),
            text_secondary: Color32::from_rgb(0xC3, 0xC6, 0xCF),
            text_muted: Color32::from_rgb(0xA6, 0xA9, 0xB2),
            console_background: Color32::from_rgb(0x0D, 0x0F, 0x14),
            console_header: Color32::from_rgb(0x0D, 0x0F, 0x14),
            console_border: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 22),
            console_line_number: Color32::from_rgb(0x8E, 0x96, 0xAE),
            console_title_text: Color32::from_rgb(0xE3, 0xE2, 0xE9),
            console_muted_text: Color32::from_rgb(0xB6, 0xBD, 0xD3),
            console_error_text: Color32::from_rgb(0xFF, 0xB4, 0xAB),
            console_warn_text: Color32::from_rgb(0xF5, 0xC2, 0x6B),
            console_info_text: Color32::from_rgb(0xA8, 0xC8, 0xFA),
            console_body_text: Color32::from_rgb(0xE3, 0xE2, 0xE9),
        }
    }

    pub fn light() -> Self {
        Self {
            is_dark: false,
            accent: Color32::from_rgb(0x13, 0x34, 0x5C),
            accent_button: Color32::from_rgb(0x13, 0x34, 0x5C),
            on_accent: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            accent_text: Color32::from_rgb(0x13, 0x34, 0x5C),
            accent_cyan: Color32::from_rgb(0x29, 0x61, 0x94),
            accent_cyan_text: Color32::from_rgb(0x13, 0x34, 0x5C),
            sidebar_selected_fill: Color32::TRANSPARENT,
            memory_tint: Color32::from_rgb(0x29, 0x61, 0x94),
            memory_text: Color32::from_rgb(0x13, 0x34, 0x5C),
            disk_tint: Color32::from_rgb(0x29, 0x61, 0x94),
            disk_text: Color32::from_rgb(0x13, 0x34, 0x5C),
            hero_glow_running: Color32::from_rgba_unmultiplied(0x29, 0x5E, 0x48, 26),
            hero_glow_idle: Color32::from_rgba_unmultiplied(0x13, 0x34, 0x5C, 20),
            hero_glow_broken: Color32::from_rgba_unmultiplied(0x8C, 0x1D, 0x18, 22),
            scrim: Color32::from_rgba_unmultiplied(0x15, 0x1B, 0x2D, 82),
            shell_background: Color32::from_rgb(0xF2, 0xF3, 0xFE),
            canvas_background: Color32::from_rgb(0xFA, 0xF8, 0xFE),
            surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_bottom: Color32::from_rgb(0xFA, 0xF8, 0xFE),
            surface_elevated: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_hover: Color32::from_rgb(0xEB, 0xED, 0xFD),
            surface_inset: Color32::from_rgb(0xF2, 0xF3, 0xFE),
            border: Color32::from_rgb(0xE5, 0xE7, 0xF1),
            border_strong: Color32::from_rgb(0xC3, 0xC7, 0xD0),
            control_border: Color32::from_rgb(0x8C, 0x93, 0xA4),
            running_dot: Color32::from_rgb(0x2E, 0x7D, 0x5B),
            running_text: Color32::from_rgb(0x29, 0x5E, 0x48),
            running_fill: Color32::from_rgb(0xDC, 0xF9, 0xE8),
            stopped_dot: Color32::from_rgb(0x73, 0x77, 0x7F),
            stopped_text: Color32::from_rgb(0x43, 0x47, 0x4E),
            stopped_fill: Color32::from_rgb(0xEB, 0xED, 0xFD),
            warning_dot: Color32::from_rgb(0x8A, 0x61, 0x00),
            warning_text: Color32::from_rgb(0x5C, 0x43, 0x00),
            warning_fill: Color32::from_rgb(0xFF, 0xEB, 0xC2),
            destructive: Color32::from_rgb(0x8C, 0x1D, 0x18),
            destructive_button: Color32::from_rgb(0xBA, 0x1A, 0x1A),
            on_destructive: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            destructive_fill: Color32::from_rgb(0xF9, 0xDB, 0xD7),
            text_primary: Color32::from_rgb(0x15, 0x1B, 0x2D),
            text_secondary: Color32::from_rgb(0x43, 0x47, 0x4E),
            text_muted: Color32::from_rgb(0x5C, 0x60, 0x66),
            console_background: Color32::from_rgb(0x2A, 0x30, 0x42),
            console_header: Color32::from_rgb(0x2A, 0x30, 0x42),
            console_border: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 20),
            console_line_number: Color32::from_rgb(0x94, 0x9C, 0xB4),
            console_title_text: Color32::from_rgb(0xEE, 0xF0, 0xFE),
            console_muted_text: Color32::from_rgb(0xB6, 0xBD, 0xD3),
            console_error_text: Color32::from_rgb(0xFF, 0xB4, 0xAB),
            console_warn_text: Color32::from_rgb(0xF5, 0xC2, 0x6B),
            console_info_text: Color32::from_rgb(0xA8, 0xC8, 0xFA),
            console_body_text: Color32::from_rgb(0xEE, 0xF0, 0xFE),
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
    /// Chips are flat (border == fill), matching the mockup.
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
}

pub struct ColimaMetrics;

impl ColimaMetrics {
    // Radii measured from design-system/colima-ui/pages/overview-mockup.png.
    pub const CARD_RADIUS: u8 = 14;
    pub const CONTROL_RADIUS: u8 = 10;
    pub const TILE_RADIUS: u8 = 8;
    pub const PILL_RADIUS: u8 = 6;
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 20.0;
}

const SUKHUMVIT_PATH: &str = "/System/Library/Fonts/Supplemental/SukhumvitSet.ttc";
const SF_MONO_PATH: &str = "/System/Library/Fonts/SFNSMono.ttf";

/// Font weights of the UI typeface. Each maps to a face of the Sukhumvit Set collection
/// (0 Thin, 1 Light, 2 Text, 3 Medium, 4 SemiBold, 5 Bold) and to an egui font family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weight {
    Regular,
    Medium,
    SemiBold,
    Bold,
}

impl Weight {
    const ALL: [Weight; 4] = [Weight::Regular, Weight::Medium, Weight::SemiBold, Weight::Bold];

    fn face(self) -> u32 {
        match self {
            Weight::Regular => 2,
            Weight::Medium => 3,
            Weight::SemiBold => 4,
            Weight::Bold => 5,
        }
    }

    fn font_name(self) -> &'static str {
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

/// Font family for headings: Sukhumvit Set Bold, or the default proportional fonts if it is missing.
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

/// Sukhumvit Set (all weights) for UI text and SF Mono for code, both loaded from macOS at
/// runtime (Apple's fonts are not ours to bundle). Missing files keep egui's default fonts.
pub fn font_definitions() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    let default_proportional = fonts.families[&egui::FontFamily::Proportional].clone();
    // Every weight family must exist: egui panics when text uses an unregistered family.
    for weight in Weight::ALL {
        fonts.families.entry(weight.family()).or_insert_with(|| default_proportional.clone());
    }

    match std::fs::read(SUKHUMVIT_PATH) {
        Ok(mut bytes) => {
            use_typo_line_height(&mut bytes);
            let blob: egui::epaint::text::Blob = Arc::new(bytes);
            for weight in Weight::ALL {
                fonts.font_data.insert(
                    weight.font_name().into(),
                    Arc::new(egui::FontData::from_blob(blob.clone(), weight.face())),
                );
                if let Some(list) = fonts.families.get_mut(&weight.family()) {
                    list.insert(0, weight.font_name().into());
                }
            }
            // Thai glyphs inside code text.
            if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                list.push(Weight::Regular.font_name().into());
            }
        }
        Err(_) => tracing::warn!("Sukhumvit Set not found at {SUKHUMVIT_PATH}; using default fonts"),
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
    visuals.window_fill = palette.surface;
    visuals.faint_bg_color = palette.surface_inset;
    visuals.extreme_bg_color = palette.surface_inset;
    visuals.override_text_color = Some(palette.text_primary);
    visuals.selection.bg_fill = palette.accent.gamma_multiply(0.35);
    visuals.selection.stroke = Stroke::new(2.0, palette.accent);

    visuals.widgets.noninteractive.bg_fill = palette.surface;
    visuals.widgets.noninteractive.weak_bg_fill = palette.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.text_secondary);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(ColimaMetrics::CONTROL_RADIUS);

    visuals.widgets.inactive.bg_fill = palette.surface;
    visuals.widgets.inactive.weak_bg_fill = palette.surface_inset;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, palette.border_strong);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, palette.text_primary);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(ColimaMetrics::CONTROL_RADIUS);

    visuals.widgets.hovered.bg_fill = palette.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = palette.surface_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.25, palette.control_border);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, palette.text_primary);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(ColimaMetrics::CONTROL_RADIUS);

    visuals.widgets.active.bg_fill = palette.accent.gamma_multiply(0.2);
    visuals.widgets.active.weak_bg_fill = palette.accent.gamma_multiply(0.2);
    visuals.widgets.active.bg_stroke = Stroke::new(2.0, palette.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, palette.text_primary);
    visuals.widgets.active.corner_radius = CornerRadius::same(ColimaMetrics::CONTROL_RADIUS);

    visuals.window_corner_radius = CornerRadius::same(ColimaMetrics::CARD_RADIUS);
    visuals.window_stroke = Stroke::new(1.0, palette.border_strong);
    visuals.window_shadow = egui::Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: if palette.is_dark {
            Color32::from_rgba_unmultiplied(0, 0, 0, 140)
        } else {
            Color32::from_rgba_unmultiplied(15, 23, 42, 42)
        },
    };
    visuals.popup_shadow = egui::Shadow {
        offset: [0, 4],
        blur: 14,
        spread: 0,
        color: if palette.is_dark {
            Color32::from_rgba_unmultiplied(0, 0, 0, 120)
        } else {
            Color32::from_rgba_unmultiplied(15, 23, 42, 32)
        },
    };

    let mut style = Style {
        visuals,
        ..Style::default()
    };
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.interact_size.y = 30.0;
    // Base type scale from the mockup; call sites override size/weight where the design does.
    style.text_styles = [
        (egui::TextStyle::Small, egui::FontId::proportional(12.0)),
        (egui::TextStyle::Body, egui::FontId::proportional(14.0)),
        (egui::TextStyle::Button, egui::FontId::new(14.0, Weight::Medium.family())),
        (egui::TextStyle::Heading, egui::FontId::new(28.0, Weight::Bold.family())),
        (egui::TextStyle::Monospace, egui::FontId::monospace(13.0)),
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
