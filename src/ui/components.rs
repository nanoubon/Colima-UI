use std::f32::consts::TAU;

use egui::{
    Align, Button, Color32, ColorImage, CornerRadius, FontFamily, FontId, Frame, Layout, Margin,
    Pos2, Rect, Response, RichText, Sense, Stroke, TextureHandle, TextureOptions, Ui, Vec2,
};

use crate::core::theme::{ColimaMetrics, ColimaPalette};
use crate::models::container::ContainerState;
use crate::models::profile::ProfileStatus;

const BRAND_ICON_PNG: &[u8] = include_bytes!("../../assets/brand_icon.png");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Error,
    Success,
}

pub fn load_brand_texture(ctx: &egui::Context) -> Option<TextureHandle> {
    let id = egui::Id::NULL.with("colima_brand_icon_texture");
    if let Some(existing) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return Some(existing);
    }
    let decoded = image::load_from_memory(BRAND_ICON_PNG).ok()?.to_rgba8();
    let size = [decoded.width() as usize, decoded.height() as usize];
    let image = ColorImage::from_rgba_unmultiplied(size, decoded.as_raw());
    let handle = ctx.load_texture("colima_brand_icon", image, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, handle.clone()));
    Some(handle)
}

pub fn brand_mark(ui: &mut Ui, palette: &ColimaPalette, size: f32) {
    if let Some(tex) = load_brand_texture(ui.ctx()) {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        ui.painter().image(
            tex.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        icon_badge(ui, "C", palette.accent, size);
    }
}

pub fn icon_badge(ui: &mut Ui, glyph: &str, tint: Color32, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same((size * 0.28).round() as u8),
        tint.gamma_multiply(0.18),
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same((size * 0.28).round() as u8),
        Stroke::new(1.0, tint.gamma_multiply(0.38)),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(size * 0.45),
        tint,
    );
}

pub fn colima_card<R>(
    ui: &mut Ui,
    palette: &ColimaPalette,
    padding: i8,
    glow_tint: Option<Color32>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let border_color = match glow_tint {
        Some(t) => t.gamma_multiply(0.32),
        None => palette.border,
    };
    Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, border_color))
        .corner_radius(CornerRadius::same(ColimaMetrics::CARD_RADIUS))
        .inner_margin(Margin::same(padding))
        .show(ui, add_contents)
        .inner
}

pub fn section_header(
    ui: &mut Ui,
    palette: &ColimaPalette,
    title: &str,
    right_content: impl FnOnce(&mut Ui),
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(title)
                .strong()
                .size(13.5)
                .color(palette.text_primary),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            right_content(ui);
        });
    });
}

pub fn primary_button(ui: &mut Ui, palette: &ColimaPalette, label: &str) -> Response {
    let btn = Button::new(RichText::new(label).strong().color(Color32::WHITE))
        .fill(palette.accent)
        .stroke(Stroke::new(1.0, palette.accent.gamma_multiply(1.1)))
        .corner_radius(CornerRadius::same(ColimaMetrics::CONTROL_RADIUS));
    ui.add(btn)
}

pub fn secondary_button(ui: &mut Ui, palette: &ColimaPalette, label: &str) -> Response {
    let btn = Button::new(RichText::new(label).color(palette.text_primary))
        .fill(palette.surface_elevated)
        .stroke(Stroke::new(1.0, palette.border_strong))
        .corner_radius(CornerRadius::same(ColimaMetrics::CONTROL_RADIUS));
    ui.add(btn)
}

pub fn destructive_button(
    ui: &mut Ui,
    palette: &ColimaPalette,
    label: &str,
    prominent: bool,
) -> Response {
    let (fill, text_color, stroke) = if prominent {
        (
            palette.destructive_button,
            Color32::WHITE,
            palette.destructive_button,
        )
    } else {
        (
            palette.destructive_fill,
            palette.destructive,
            palette.destructive.gamma_multiply(0.35),
        )
    };
    let btn = Button::new(RichText::new(label).strong().color(text_color))
        .fill(fill)
        .stroke(Stroke::new(1.0, stroke))
        .corner_radius(CornerRadius::same(ColimaMetrics::CONTROL_RADIUS));
    ui.add(btn)
}

pub fn status_pill(
    ui: &mut Ui,
    text: &str,
    text_color: Color32,
    fill_color: Color32,
    border_color: Color32,
) {
    Frame::new()
        .fill(fill_color)
        .stroke(Stroke::new(1.0, border_color))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).strong().color(text_color));
        });
}

pub fn profile_status_badge(ui: &mut Ui, palette: &ColimaPalette, status: ProfileStatus) {
    let (dot, text, fill) = match status {
        ProfileStatus::Running => (palette.running_dot, palette.running_text, palette.running_fill),
        ProfileStatus::Stopped | ProfileStatus::Unknown => {
            (palette.stopped_dot, palette.stopped_text, palette.stopped_fill)
        }
        ProfileStatus::Broken => (
            palette.destructive,
            palette.destructive,
            palette.destructive_fill,
        ),
    };
    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, dot.gamma_multiply(0.28)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 3.5, dot);
                ui.label(RichText::new(status.as_str()).size(11.0).strong().color(text));
            });
        });
}

pub fn container_state_badge(ui: &mut Ui, palette: &ColimaPalette, state: ContainerState) {
    let (dot, text, fill) = match state {
        ContainerState::Running => (palette.running_dot, palette.running_text, palette.running_fill),
        ContainerState::Paused | ContainerState::Restarting => {
            (palette.warning_dot, palette.warning_text, palette.warning_fill)
        }
        ContainerState::Removing | ContainerState::Dead => (
            palette.destructive,
            palette.destructive,
            palette.destructive_fill,
        ),
        ContainerState::Exited | ContainerState::Created | ContainerState::Unknown => {
            (palette.stopped_dot, palette.stopped_text, palette.stopped_fill)
        }
    };
    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, dot.gamma_multiply(0.28)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 3.0, dot);
                ui.label(RichText::new(state.label()).size(11.0).strong().color(text));
            });
        });
}

pub fn meta_chip(
    ui: &mut Ui,
    palette: &ColimaPalette,
    text: &str,
    monospaced: bool,
    tint: Option<Color32>,
) {
    let (fill, text_color, border) = match tint {
        Some(t) => (t.gamma_multiply(0.14), t, t.gamma_multiply(0.28)),
        None => (palette.surface_inset, palette.text_secondary, palette.border),
    };
    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(ColimaMetrics::PILL_RADIUS))
        .inner_margin(Margin::symmetric(7, 3))
        .show(ui, |ui| {
            let mut rt = RichText::new(text).size(11.0).color(text_color);
            if monospaced {
                rt = rt.monospace();
            }
            ui.label(rt);
        });
}

pub fn notice_banner(
    ui: &mut Ui,
    palette: &ColimaPalette,
    kind: NoticeKind,
    message: &str,
    show_copy: bool,
) -> bool {
    let mut dismissed = false;
    let (accent, fill) = match kind {
        NoticeKind::Error => (palette.destructive, palette.destructive_fill),
        NoticeKind::Success => (palette.running_dot, palette.running_fill),
    };

    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, accent.gamma_multiply(0.35)))
        .corner_radius(CornerRadius::same(ColimaMetrics::CONTROL_RADIUS))
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let prefix = match kind {
                    NoticeKind::Error => "!",
                    NoticeKind::Success => "✓",
                };
                ui.label(RichText::new(prefix).strong().color(accent));
                ui.label(RichText::new(message).size(12.0).color(palette.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_button(ui, palette, "Dismiss").clicked() {
                        dismissed = true;
                    }
                    if show_copy && secondary_button(ui, palette, "Copy").clicked() {
                        ui.ctx().copy_text(message.to_string());
                    }
                });
            });
        });

    dismissed
}

pub fn command_preview_box(ui: &mut Ui, palette: &ColimaPalette, command: &str) {
    Frame::new()
        .fill(palette.console_background)
        .stroke(Stroke::new(1.0, palette.console_border))
        .corner_radius(CornerRadius::same(ColimaMetrics::CONTROL_RADIUS))
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("$")
                        .monospace()
                        .strong()
                        .color(palette.accent_cyan),
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(command)
                            .monospace()
                            .size(12.0)
                            .color(palette.console_body_text),
                    )
                    .wrap(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.small_button("Copy").clicked() {
                        ui.ctx().copy_text(command.to_string());
                    }
                });
            });
        });
}

pub fn empty_state(
    ui: &mut Ui,
    palette: &ColimaPalette,
    badge: &str,
    title: &str,
    message: &str,
    tint: Color32,
    action_ui: impl FnOnce(&mut Ui),
) {
    ui.vertical_centered(|ui| {
        ui.add_space(40.0);
        colima_card(ui, palette, 24, Some(tint), |ui| {
            ui.set_max_width(440.0);
            ui.vertical_centered(|ui| {
                icon_badge(ui, badge, tint, 48.0);
                ui.add_space(12.0);
                ui.label(
                    RichText::new(title)
                        .size(17.0)
                        .strong()
                        .color(palette.text_primary),
                );
                ui.add_space(6.0);
                ui.label(RichText::new(message).size(13.0).color(palette.text_secondary));
                ui.add_space(14.0);
                action_ui(ui);
            });
        });
    });
}

#[allow(clippy::too_many_arguments)]
pub fn resource_gauge_card(
    ui: &mut Ui,
    palette: &ColimaPalette,
    title: &str,
    value: &str,
    subtitle: &str,
    ratio_badge: Option<&str>,
    fraction: Option<f32>,
    tint: Color32,
) {
    colima_card(ui, palette, 14, Some(tint), |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(title)
                    .size(11.5)
                    .strong()
                    .color(palette.text_secondary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if let Some(badge) = ratio_badge {
                    meta_chip(ui, palette, badge, true, Some(tint));
                }
            });
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if let Some(frac) = fraction {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                let center = rect.center();
                let radius = 14.0;
                let painter = ui.painter();
                painter.circle_stroke(center, radius, Stroke::new(4.0, palette.surface_inset));
                draw_arc(
                    painter,
                    center,
                    radius,
                    -TAU / 4.0,
                    frac.clamp(0.0, 1.0) * TAU,
                    Stroke::new(4.0, tint),
                );
                ui.add_space(4.0);
            }
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(value)
                        .size(18.0)
                        .strong()
                        .color(palette.text_primary),
                );
                ui.label(
                    RichText::new(subtitle)
                        .size(11.5)
                        .color(palette.text_secondary),
                );
            });
        });
    });
}

fn draw_arc(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    start_angle: f32,
    sweep: f32,
    stroke: Stroke,
) {
    if sweep <= 0.01 {
        return;
    }
    let segments = 24;
    let points: Vec<Pos2> = (0..=segments)
        .map(|i| {
            let t = i as f32 / segments as f32;
            let angle = start_angle + sweep * t;
            Pos2::new(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
            )
        })
        .collect();
    painter.add(egui::Shape::line(points, stroke));
}

pub fn stat_card(
    ui: &mut Ui,
    palette: &ColimaPalette,
    title: &str,
    value: &str,
    subtitle: Option<&str>,
    tint: Color32,
) {
    colima_card(ui, palette, 12, Some(tint), |ui| {
        ui.label(
            RichText::new(title)
                .size(11.0)
                .strong()
                .color(palette.text_secondary),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(value)
                .size(15.0)
                .strong()
                .monospace()
                .color(palette.text_primary),
        );
        if let Some(sub) = subtitle {
            ui.label(RichText::new(sub).size(11.0).color(palette.text_secondary));
        }
    });
}

pub fn sparkline_chart_card(
    ui: &mut Ui,
    palette: &ColimaPalette,
    title: &str,
    badge_text: &str,
    values: &[f64],
    min_top: f64,
    tint: Color32,
) {
    colima_card(ui, palette, 14, None, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(title)
                    .size(13.0)
                    .strong()
                    .color(palette.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                meta_chip(ui, palette, badge_text, true, Some(tint));
            });
        });
        ui.add_space(8.0);

        let desired_size = Vec2::new(ui.available_width().max(120.0), 108.0);
        let (rect, _) = ui.allocate_exact_size(desired_size, Sense::hover());
        let painter = ui.painter();

        let max_val = values
            .iter()
            .copied()
            .fold(min_top, f64::max)
            .max(0.001);

        let left_pad = 42.0;
        let chart_rect = Rect::from_min_max(
            Pos2::new(rect.left() + left_pad, rect.top() + 6.0),
            Pos2::new(rect.right() - 4.0, rect.bottom() - 6.0),
        );

        for step in 0..=2 {
            let frac = step as f32 / 2.0;
            let y = chart_rect.bottom() - frac * chart_rect.height();
            painter.line_segment(
                [Pos2::new(chart_rect.left(), y), Pos2::new(chart_rect.right(), y)],
                Stroke::new(0.6, palette.border),
            );
            let label_val = max_val * frac as f64;
            painter.text(
                Pos2::new(chart_rect.left() - 6.0, y),
                egui::Align2::RIGHT_CENTER,
                format!("{label_val:.1}"),
                FontId::new(10.0, FontFamily::Monospace),
                palette.text_muted,
            );
        }

        if values.len() >= 2 {
            let count = values.len();
            let points: Vec<Pos2> = values
                .iter()
                .enumerate()
                .map(|(i, &v)| {
                    let x = chart_rect.left()
                        + (i as f32 / (count - 1) as f32) * chart_rect.width();
                    let norm = (v / max_val).clamp(0.0, 1.0) as f32;
                    let y = chart_rect.bottom() - norm * chart_rect.height();
                    Pos2::new(x, y)
                })
                .collect();

            let mut fill_points = points.clone();
            fill_points.push(Pos2::new(chart_rect.right(), chart_rect.bottom()));
            fill_points.push(Pos2::new(chart_rect.left(), chart_rect.bottom()));
            painter.add(egui::Shape::convex_polygon(
                fill_points,
                tint.gamma_multiply(0.16),
                Stroke::NONE,
            ));
            painter.add(egui::Shape::line(points, Stroke::new(2.0, tint)));
        }
    });
}

pub fn segmented_control<T: Copy + PartialEq>(
    ui: &mut Ui,
    palette: &ColimaPalette,
    items: &[T],
    selected: &mut T,
    label_fn: impl Fn(T) -> &'static str,
) -> bool {
    let mut changed = false;
    Frame::new()
        .fill(palette.surface_inset)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(CornerRadius::same(ColimaMetrics::CONTROL_RADIUS))
        .inner_margin(Margin::same(2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for &item in items {
                    let is_selected = *selected == item;
                    let fill = if is_selected {
                        palette.surface_elevated
                    } else {
                        Color32::TRANSPARENT
                    };
                    let stroke = if is_selected {
                        Stroke::new(1.0, palette.border_strong)
                    } else {
                        Stroke::NONE
                    };
                    let text_color = if is_selected {
                        palette.text_primary
                    } else {
                        palette.text_secondary
                    };
                    let btn = Button::new(RichText::new(label_fn(item)).size(12.0).color(text_color))
                        .fill(fill)
                        .stroke(stroke)
                        .corner_radius(CornerRadius::same(ColimaMetrics::PILL_RADIUS));
                    if ui.add(btn).clicked() {
                        *selected = item;
                        changed = true;
                    }
                }
            });
        });
    changed
}

pub fn terminal_header(
    ui: &mut Ui,
    palette: &ColimaPalette,
    title: &str,
    is_streaming: bool,
    right_actions: impl FnOnce(&mut Ui),
) {
    Frame::new()
        .fill(palette.console_header)
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                for c in [
                    Color32::from_rgb(0xFF, 0x5F, 0x56),
                    Color32::from_rgb(0xFF, 0xBD, 0x2E),
                    Color32::from_rgb(0x27, 0xC9, 0x3F),
                ] {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(9.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 4.0, c);
                }
                ui.add_space(4.0);
                ui.label(
                    RichText::new(title)
                        .monospace()
                        .size(11.5)
                        .color(Color32::from_rgba_unmultiplied(255, 255, 255, 200)),
                );
                if is_streaming {
                    status_pill(
                        ui,
                        "LIVE",
                        palette.running_text,
                        palette.running_fill,
                        palette.running_dot.gamma_multiply(0.3),
                    );
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    right_actions(ui);
                });
            });
        });
}

pub fn console_line_text(ui: &mut Ui, palette: &ColimaPalette, line: &str) {
    let trimmed = line.trim_start();
    let color = if trimmed.starts_with("Error:")
        || trimmed.contains("ERR")
        || trimmed.contains("fatal")
    {
        palette.console_error_text
    } else if trimmed.starts_with("WARN") || trimmed.contains("warning") {
        palette.console_warn_text
    } else if trimmed.starts_with("INFO") || trimmed.starts_with('$') {
        palette.console_info_text
    } else {
        palette.console_body_text
    };
    ui.add(
        egui::Label::new(
            RichText::new(line)
                .monospace()
                .size(12.0)
                .color(color),
        )
        .wrap(),
    );
}
