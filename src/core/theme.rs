use std::sync::Arc;

use egui::{Color32, CornerRadius, Stroke, Style, Visuals};

use crate::core::settings::AppearanceMode;

/// Centralized adaptive Light/Dark design tokens for Colima UI ("Sapphire Glass & Precision Bento").
#[derive(Debug, Clone, Copy)]
pub struct ColimaPalette {
    pub is_dark: bool,
    pub accent: Color32,
    pub accent_button: Color32,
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
            accent: Color32::from_rgb(0x4D, 0x9B, 0xFF),
            accent_button: Color32::from_rgb(0x25, 0x63, 0xEB),
            accent_text: Color32::from_rgb(0x60, 0xA5, 0xFA),
            accent_cyan: Color32::from_rgb(0x22, 0xD3, 0xEE),
            accent_cyan_text: Color32::from_rgb(0x38, 0xBD, 0xF8),
            sidebar_selected_fill: Color32::from_rgba_unmultiplied(0x4D, 0x9B, 0xFF, 46),
            memory_tint: Color32::from_rgb(0xA7, 0x8B, 0xFA),
            memory_text: Color32::from_rgb(0xC4, 0xB5, 0xFD),
            disk_tint: Color32::from_rgb(0x2D, 0xD4, 0xBF),
            disk_text: Color32::from_rgb(0x5E, 0xEA, 0xD4),

            hero_glow_running: Color32::from_rgba_unmultiplied(0x10, 0xB9, 0x81, 48),
            hero_glow_idle: Color32::from_rgba_unmultiplied(0x4D, 0x9B, 0xFF, 41),
            hero_glow_broken: Color32::from_rgba_unmultiplied(0xF8, 0x71, 0x71, 43),
            scrim: Color32::from_rgba_unmultiplied(0x04, 0x07, 0x0F, 165),

            shell_background: Color32::from_rgb(0x08, 0x0C, 0x14),
            canvas_background: Color32::from_rgb(0x0D, 0x12, 0x1F),
            surface: Color32::from_rgb(0x14, 0x1C, 0x2E),
            surface_bottom: Color32::from_rgb(0x10, 0x17, 0x26),
            surface_elevated: Color32::from_rgb(0x1B, 0x25, 0x3D),
            surface_hover: Color32::from_rgb(0x21, 0x2D, 0x4A),
            surface_inset: Color32::from_rgb(0x09, 0x0D, 0x17),
            border: Color32::from_rgba_unmultiplied(255, 255, 255, 24),
            border_strong: Color32::from_rgba_unmultiplied(255, 255, 255, 45),

            running_dot: Color32::from_rgb(0x34, 0xD3, 0x99),
            running_text: Color32::from_rgb(0x6E, 0xE7, 0xB7),
            running_fill: Color32::from_rgba_unmultiplied(0x10, 0xB9, 0x81, 43),
            stopped_dot: Color32::from_rgb(0x94, 0xA3, 0xB8),
            stopped_text: Color32::from_rgb(0xCB, 0xD5, 0xE1),
            stopped_fill: Color32::from_rgba_unmultiplied(0x94, 0xA3, 0xB8, 36),
            warning_dot: Color32::from_rgb(0xFB, 0xBF, 0x24),
            warning_text: Color32::from_rgb(0xFD, 0xE6, 0x8A),
            warning_fill: Color32::from_rgba_unmultiplied(0xFB, 0xBF, 0x24, 43),
            destructive: Color32::from_rgb(0xFB, 0x71, 0x85),
            destructive_button: Color32::from_rgb(0xE1, 0x1D, 0x48),
            destructive_fill: Color32::from_rgba_unmultiplied(0xFB, 0x71, 0x85, 41),

            text_primary: Color32::from_rgb(0xF8, 0xFA, 0xFC),
            text_secondary: Color32::from_rgb(0x94, 0xA3, 0xB8),
            text_muted: Color32::from_rgb(0x8B, 0x9B, 0xB4),

            console_background: Color32::from_rgb(0x0A, 0x0E, 0x17),
            console_header: Color32::from_rgb(0x12, 0x18, 0x26),
            console_border: Color32::from_rgba_unmultiplied(255, 255, 255, 26),
            console_line_number: Color32::from_rgb(0x7E, 0x8C, 0xA3),
            console_title_text: Color32::from_rgb(0xCB, 0xD5, 0xE1),
            console_muted_text: Color32::from_rgb(0x94, 0xA3, 0xB8),
            console_error_text: Color32::from_rgb(0xFB, 0x71, 0x85),
            console_warn_text: Color32::from_rgb(0xFB, 0xBF, 0x24),
            console_info_text: Color32::from_rgb(0x60, 0xA5, 0xFA),
            console_body_text: Color32::from_rgb(0xE2, 0xE8, 0xF0),
        }
    }

    pub fn light() -> Self {
        Self {
            is_dark: false,
            accent: Color32::from_rgb(0x1D, 0x64, 0xF2),
            accent_button: Color32::from_rgb(0x1D, 0x4E, 0xD8),
            accent_text: Color32::from_rgb(0x1D, 0x4E, 0xD8),
            accent_cyan: Color32::from_rgb(0x02, 0x84, 0xC7),
            accent_cyan_text: Color32::from_rgb(0x07, 0x59, 0x85),
            sidebar_selected_fill: Color32::from_rgba_unmultiplied(0x1D, 0x64, 0xF2, 31),
            memory_tint: Color32::from_rgb(0x7C, 0x3A, 0xED),
            memory_text: Color32::from_rgb(0x6D, 0x28, 0xD9),
            disk_tint: Color32::from_rgb(0x0D, 0x94, 0x88),
            disk_text: Color32::from_rgb(0x0F, 0x76, 0x6E),

            hero_glow_running: Color32::from_rgba_unmultiplied(0x10, 0xB9, 0x81, 31),
            hero_glow_idle: Color32::from_rgba_unmultiplied(0x1D, 0x64, 0xF2, 26),
            hero_glow_broken: Color32::from_rgba_unmultiplied(0xC8, 0x28, 0x1E, 26),
            scrim: Color32::from_rgba_unmultiplied(0x0F, 0x17, 0x2A, 105),

            shell_background: Color32::from_rgb(0xE4, 0xEA, 0xF4),
            canvas_background: Color32::from_rgb(0xF4, 0xF7, 0xFC),
            surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_bottom: Color32::from_rgb(0xFA, 0xFB, 0xFD),
            surface_elevated: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_hover: Color32::from_rgb(0xEB, 0xF1, 0xFA),
            surface_inset: Color32::from_rgb(0xE7, 0xEE, 0xF8),
            border: Color32::from_rgba_unmultiplied(0x0F, 0x17, 0x2A, 28),
            border_strong: Color32::from_rgba_unmultiplied(0x0F, 0x17, 0x2A, 48),

            running_dot: Color32::from_rgb(0x10, 0xB9, 0x81),
            running_text: Color32::from_rgb(0x04, 0x78, 0x57),
            running_fill: Color32::from_rgba_unmultiplied(0x10, 0xB9, 0x81, 36),
            stopped_dot: Color32::from_rgb(0x64, 0x74, 0x8B),
            stopped_text: Color32::from_rgb(0x33, 0x41, 0x55),
            stopped_fill: Color32::from_rgba_unmultiplied(0x64, 0x74, 0x8B, 33),
            warning_dot: Color32::from_rgb(0xD9, 0x77, 0x06),
            warning_text: Color32::from_rgb(0x92, 0x40, 0x0E),
            warning_fill: Color32::from_rgba_unmultiplied(0xD9, 0x77, 0x06, 36),
            destructive: Color32::from_rgb(0xB9, 0x1C, 0x1C),
            destructive_button: Color32::from_rgb(0xB9, 0x1C, 0x1C),
            destructive_fill: Color32::from_rgba_unmultiplied(0xC8, 0x28, 0x1E, 26),

            text_primary: Color32::from_rgb(0x0F, 0x17, 0x2A),
            text_secondary: Color32::from_rgb(0x47, 0x55, 0x69),
            text_muted: Color32::from_rgb(0x52, 0x60, 0x75),

            console_background: Color32::from_rgb(0x0A, 0x0E, 0x17),
            console_header: Color32::from_rgb(0x12, 0x18, 0x26),
            console_border: Color32::from_rgba_unmultiplied(255, 255, 255, 26),
            console_line_number: Color32::from_rgb(0x7E, 0x8C, 0xA3),
            console_title_text: Color32::from_rgb(0xCB, 0xD5, 0xE1),
            console_muted_text: Color32::from_rgb(0x94, 0xA3, 0xB8),
            console_error_text: Color32::from_rgb(0xFB, 0x71, 0x85),
            console_warn_text: Color32::from_rgb(0xFB, 0xBF, 0x24),
            console_info_text: Color32::from_rgb(0x60, 0xA5, 0xFA),
            console_body_text: Color32::from_rgb(0xE2, 0xE8, 0xF0),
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
    pub fn chip_colors(&self, tint: Option<Color32>) -> (Color32, Color32, Color32) {
        let Some(t) = tint else {
            return (self.surface_inset, self.text_secondary, self.border);
        };
        if t == self.accent {
            (
                t.gamma_multiply(0.14),
                self.accent_text,
                t.gamma_multiply(0.28),
            )
        } else if t == self.accent_cyan {
            (
                t.gamma_multiply(0.14),
                self.accent_cyan_text,
                t.gamma_multiply(0.28),
            )
        } else if t == self.memory_tint {
            (
                t.gamma_multiply(0.14),
                self.memory_text,
                t.gamma_multiply(0.28),
            )
        } else if t == self.disk_tint {
            (
                t.gamma_multiply(0.14),
                self.disk_text,
                t.gamma_multiply(0.28),
            )
        } else if t == self.running_dot {
            (
                self.running_fill,
                self.running_text,
                t.gamma_multiply(0.28),
            )
        } else if t == self.warning_dot {
            (
                self.warning_fill,
                self.warning_text,
                t.gamma_multiply(0.28),
            )
        } else if t == self.stopped_dot {
            (
                self.stopped_fill,
                self.stopped_text,
                t.gamma_multiply(0.28),
            )
        } else if t == self.destructive {
            (
                self.destructive_fill,
                self.destructive,
                t.gamma_multiply(0.28),
            )
        } else {
            (
                t.gamma_multiply(0.14),
                self.text_primary,
                t.gamma_multiply(0.28),
            )
        }
    }
}

pub struct ColimaMetrics;

impl ColimaMetrics {
    pub const CARD_RADIUS: u8 = 12;
    pub const CONTROL_RADIUS: u8 = 8;
    pub const PILL_RADIUS: u8 = 6;
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 20.0;
}

const SUKHUMVIT_PATH: &str = "/System/Library/Fonts/Supplemental/SukhumvitSet.ttc";
// Faces in the .ttc: 0 Thin, 1 Light, 2 Text (regular), 3 Medium, 4 SemiBold, 5 Bold.
const SUKHUMVIT_TEXT_FACE: u32 = 2;
const SUKHUMVIT_BOLD_FACE: u32 = 5;
const BOLD_FAMILY: &str = "bold";

/// Font family for headings: Sukhumvit Set Bold, or the default proportional fonts if it is missing.
pub fn bold_family() -> egui::FontFamily {
    egui::FontFamily::Name(BOLD_FAMILY.into())
}

/// Sukhumvit Set as the primary UI font (and Thai fallback for monospace), Bold for `bold_family()`.
/// Loaded from macOS at runtime (Apple's font is not ours to bundle); keeps egui defaults if missing.
pub fn font_definitions() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    let default_proportional = fonts.families[&egui::FontFamily::Proportional].clone();
    // The bold family must always exist: egui panics when text uses an unregistered family.
    fonts.families.insert(bold_family(), default_proportional);

    let Ok(bytes) = std::fs::read(SUKHUMVIT_PATH) else {
        tracing::warn!("Sukhumvit Set not found at {SUKHUMVIT_PATH}; using default fonts");
        return fonts;
    };
    let blob: egui::epaint::text::Blob = Arc::new(bytes);
    for (name, face, family) in [
        ("sukhumvit", SUKHUMVIT_TEXT_FACE, egui::FontFamily::Proportional),
        ("sukhumvit-bold", SUKHUMVIT_BOLD_FACE, bold_family()),
    ] {
        fonts
            .font_data
            .insert(name.into(), Arc::new(egui::FontData::from_blob(blob.clone(), face)));
        if let Some(list) = fonts.families.get_mut(&family) {
            list.insert(0, name.into());
        }
    }
    if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
        list.push("sukhumvit".into());
    }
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

    visuals.widgets.inactive.bg_fill = palette.surface_elevated;
    visuals.widgets.inactive.weak_bg_fill = palette.surface_inset;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, palette.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, palette.text_primary);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(ColimaMetrics::CONTROL_RADIUS);

    visuals.widgets.hovered.bg_fill = palette.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = palette.surface_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, palette.border_strong);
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
    style.spacing.interact_size.y = 26.0;
    let theme_pref = match mode {
        AppearanceMode::Dark => egui::ThemePreference::Dark,
        AppearanceMode::Light => egui::ThemePreference::Light,
        AppearanceMode::System => egui::ThemePreference::System,
    };
    ctx.set_theme(theme_pref);
    ctx.set_global_style(style);

    palette
}
