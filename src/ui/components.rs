use std::f32::consts::TAU;
use std::fmt::Debug;
use std::hash::Hash;
use std::time::Duration;

use egui::epaint::{Mesh, Vertex};
use egui::{
    Align, Button, Color32, ColorImage, CornerRadius, CursorIcon, FontFamily, FontId, Frame,
    Layout, Margin, Pos2, Rect, Response, RichText, Sense, Stroke, TextureHandle, TextureOptions,
    Ui, Vec2,
};

use crate::core::theme::{bold_family, ColimaMetrics, ColimaPalette};
use crate::models::container::ContainerState;
use crate::models::profile::ProfileStatus;

const BRAND_ICON_PNG: &[u8] = include_bytes!("../../assets/brand_icon.png");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Error,
    Success,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiIcon {
    Refresh,
    Settings,
    Play,
    Stop,
    Close,
    MoreHoriz,
    Plus,
    ChevronRight,
    ChevronDown,
    Copy,
    Check,
    ExternalLink,
    Sun,
    Moon,
    Monitor,
    Terminal,
    Boxes,
    Layers,
    Sliders,
}

pub fn paint_icon(painter: &egui::Painter, rect: Rect, icon: UiIcon, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.27;
    let stroke = Stroke::new(1.5, color);

    match icon {
        UiIcon::Refresh => {
            draw_arc(painter, c, r, -0.35, TAU * 0.72, stroke);
            let arrow_angle = -0.35 + TAU * 0.72;
            let tip = Pos2::new(c.x + r * arrow_angle.cos(), c.y + r * arrow_angle.sin());
            let dir = Vec2::new(-arrow_angle.sin(), arrow_angle.cos());
            let rad = Vec2::new(arrow_angle.cos(), arrow_angle.sin());
            painter.line_segment([tip, tip - dir * 2.6 + rad * 1.9], stroke);
            painter.line_segment([tip, tip - dir * 2.6 - rad * 1.9], stroke);
        }
        UiIcon::Settings => {
            painter.circle_stroke(c, r * 0.42, stroke);
            painter.circle_stroke(c, r * 0.78, Stroke::new(1.3, color.gamma_multiply(0.85)));
            for i in 0..6 {
                let a = (i as f32) * (TAU / 6.0);
                let p1 = Pos2::new(c.x + r * 0.76 * a.cos(), c.y + r * 0.76 * a.sin());
                let p2 = Pos2::new(c.x + r * 1.05 * a.cos(), c.y + r * 1.05 * a.sin());
                painter.line_segment([p1, p2], stroke);
            }
        }
        UiIcon::Play => {
            let pts = vec![
                Pos2::new(c.x - r * 0.45, c.y - r * 0.75),
                Pos2::new(c.x + r * 0.85, c.y),
                Pos2::new(c.x - r * 0.45, c.y + r * 0.75),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        UiIcon::Stop => {
            let sq = Rect::from_center_size(c, Vec2::splat(r * 1.3));
            painter.rect_filled(sq, CornerRadius::same(2), color);
        }
        UiIcon::Close => {
            let d = r * 0.72;
            painter.line_segment([Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)], stroke);
            painter.line_segment([Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)], stroke);
        }
        UiIcon::MoreHoriz => {
            for dx in [-r * 0.75, 0.0, r * 0.75] {
                painter.circle_filled(Pos2::new(c.x + dx, c.y), 1.4, color);
            }
        }
        UiIcon::Plus => {
            let d = r * 0.8;
            painter.line_segment([Pos2::new(c.x - d, c.y), Pos2::new(c.x + d, c.y)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y - d), Pos2::new(c.x, c.y + d)], stroke);
        }
        UiIcon::ChevronRight => {
            let w = r * 0.42;
            let h = r * 0.72;
            painter.add(egui::Shape::line(
                vec![
                    Pos2::new(c.x - w * 0.5, c.y - h),
                    Pos2::new(c.x + w, c.y),
                    Pos2::new(c.x - w * 0.5, c.y + h),
                ],
                stroke,
            ));
        }
        UiIcon::ChevronDown => {
            let w = r * 0.72;
            let h = r * 0.42;
            painter.add(egui::Shape::line(
                vec![
                    Pos2::new(c.x - w, c.y - h * 0.5),
                    Pos2::new(c.x, c.y + h),
                    Pos2::new(c.x + w, c.y - h * 0.5),
                ],
                stroke,
            ));
        }
        UiIcon::Copy => {
            let front = Rect::from_min_max(
                Pos2::new(c.x - r * 0.65, c.y - r * 0.35),
                Pos2::new(c.x + r * 0.45, c.y + r * 0.85),
            );
            painter.rect_stroke(front, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
            painter.add(egui::Shape::line(
                vec![
                    Pos2::new(c.x - r * 0.25, c.y - r * 0.35),
                    Pos2::new(c.x - r * 0.25, c.y - r * 0.75),
                    Pos2::new(c.x + r * 0.75, c.y - r * 0.75),
                    Pos2::new(c.x + r * 0.75, c.y + r * 0.45),
                    Pos2::new(c.x + r * 0.45, c.y + r * 0.45),
                ],
                stroke,
            ));
        }
        UiIcon::Check => {
            painter.add(egui::Shape::line(
                vec![
                    Pos2::new(c.x - r * 0.75, c.y + r * 0.05),
                    Pos2::new(c.x - r * 0.15, c.y + r * 0.65),
                    Pos2::new(c.x + r * 0.85, c.y - r * 0.55),
                ],
                stroke,
            ));
        }
        UiIcon::ExternalLink => {
            let d = r * 0.65;
            painter.add(egui::Shape::line(
                vec![
                    Pos2::new(c.x - d * 0.2, c.y - d),
                    Pos2::new(c.x + d, c.y - d),
                    Pos2::new(c.x + d, c.y + d * 0.2),
                ],
                stroke,
            ));
            painter.line_segment([Pos2::new(c.x - d * 0.6, c.y + d * 0.6), Pos2::new(c.x + d, c.y - d)], stroke);
        }
        UiIcon::Sun => {
            painter.circle_stroke(c, r * 0.46, stroke);
            for i in 0..8 {
                let a = (i as f32) * (TAU / 8.0);
                let p1 = Pos2::new(c.x + r * 0.76 * a.cos(), c.y + r * 0.76 * a.sin());
                let p2 = Pos2::new(c.x + r * 1.05 * a.cos(), c.y + r * 1.05 * a.sin());
                painter.line_segment([p1, p2], stroke);
            }
        }
        UiIcon::Moon => {
            draw_arc(painter, c, r * 0.8, 0.7, TAU * 0.62, stroke);
            draw_arc(
                painter,
                Pos2::new(c.x + r * 0.35, c.y - r * 0.25),
                r * 0.58,
                1.3,
                TAU * 0.46,
                stroke,
            );
        }
        UiIcon::Monitor => {
            let screen = Rect::from_center_size(
                Pos2::new(c.x, c.y - r * 0.15),
                Vec2::new(r * 1.8, r * 1.25),
            );
            painter.rect_stroke(screen, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
            painter.line_segment(
                [Pos2::new(c.x - r * 0.45, c.y + r * 0.8), Pos2::new(c.x + r * 0.45, c.y + r * 0.8)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x, screen.bottom()), Pos2::new(c.x, c.y + r * 0.8)],
                stroke,
            );
        }
        UiIcon::Terminal => {
            let box_rect = Rect::from_center_size(c, Vec2::new(r * 1.85, r * 1.45));
            painter.rect_stroke(box_rect, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
            painter.add(egui::Shape::line(
                vec![
                    Pos2::new(c.x - r * 0.55, c.y - r * 0.28),
                    Pos2::new(c.x - r * 0.15, c.y),
                    Pos2::new(c.x - r * 0.55, c.y + r * 0.28),
                ],
                stroke,
            ));
            painter.line_segment(
                [Pos2::new(c.x + r * 0.05, c.y + r * 0.28), Pos2::new(c.x + r * 0.55, c.y + r * 0.28)],
                stroke,
            );
        }
        UiIcon::Boxes => {
            let gap = 1.4;
            let r1 = Rect::from_min_max(Pos2::new(c.x - r, c.y - r), Pos2::new(c.x - gap, c.y - gap));
            let r2 = Rect::from_min_max(Pos2::new(c.x + gap, c.y - r), Pos2::new(c.x + r, c.y - gap));
            let r3 = Rect::from_min_max(Pos2::new(c.x - r, c.y + gap), Pos2::new(c.x - gap, c.y + r));
            let r4 = Rect::from_min_max(Pos2::new(c.x + gap, c.y + gap), Pos2::new(c.x + r, c.y + r));
            for sq in [r1, r2, r3, r4] {
                painter.rect_stroke(sq, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
            }
        }
        UiIcon::Layers => {
            let diamond = vec![
                Pos2::new(c.x, c.y - r * 0.9),
                Pos2::new(c.x + r * 0.95, c.y - r * 0.32),
                Pos2::new(c.x, c.y + r * 0.24),
                Pos2::new(c.x - r * 0.95, c.y - r * 0.32),
                Pos2::new(c.x, c.y - r * 0.9),
            ];
            painter.add(egui::Shape::line(diamond, stroke));
            for dy in [r * 0.42, r * 0.85] {
                painter.add(egui::Shape::line(
                    vec![
                        Pos2::new(c.x - r * 0.95, c.y + dy - r * 0.42),
                        Pos2::new(c.x, c.y + dy + r * 0.14),
                        Pos2::new(c.x + r * 0.95, c.y + dy - r * 0.42),
                    ],
                    stroke,
                ));
            }
        }
        UiIcon::Sliders => {
            for (dy, dot_x) in [(-r * 0.42, -r * 0.25), (r * 0.42, r * 0.3)] {
                painter.line_segment(
                    [Pos2::new(c.x - r * 0.8, c.y + dy), Pos2::new(c.x + r * 0.8, c.y + dy)],
                    stroke,
                );
                painter.circle_filled(Pos2::new(c.x + dot_x, c.y + dy), 2.0, color);
            }
        }
    }
}

/// Visible keyboard-focus ring (accent, outside the control) so Tab navigation is trackable.
pub fn paint_focus_ring(ui: &Ui, palette: &ColimaPalette, rect: Rect, resp: &Response, radius: u8) {
    if resp.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            CornerRadius::same(radius + 2),
            Stroke::new(2.0, palette.accent),
            egui::StrokeKind::Outside,
        );
    }
}

pub fn icon_button(
    ui: &mut Ui,
    palette: &ColimaPalette,
    icon: UiIcon,
    tooltip: &str,
    enabled: bool,
    tint: Option<Color32>,
) -> Response {
    let desired = Vec2::splat(26.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(desired, sense);

    let (fill, border, fg) = if !enabled {
        (
            palette.surface_inset,
            palette.border,
            palette.text_muted.gamma_multiply(0.5),
        )
    } else if let Some(t) = tint {
        let base_fill = t.gamma_multiply(if resp.hovered() { 0.24 } else { 0.14 });
        let stroke_col = t.gamma_multiply(if resp.hovered() { 0.55 } else { 0.3 });
        let (_, chip_fg, _) = palette.chip_colors(Some(t));
        (base_fill, stroke_col, chip_fg)
    } else if resp.hovered() || resp.has_focus() {
        (palette.surface_hover, palette.border_strong, palette.text_primary)
    } else {
        (palette.surface_elevated, palette.border_strong, palette.text_primary)
    };

    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(ColimaMetrics::CONTROL_RADIUS), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(ColimaMetrics::CONTROL_RADIUS),
        Stroke::new(if resp.has_focus() { 2.0 } else { 1.0 }, border),
        egui::StrokeKind::Inside,
    );
    paint_icon(painter, rect, icon, fg);
    paint_focus_ring(ui, palette, rect, &resp, ColimaMetrics::CONTROL_RADIUS);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tooltip));

    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.on_hover_text(tooltip)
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

/// Text in the heading font (Sukhumvit Set Bold).
pub fn heading_text(text: impl Into<String>) -> RichText {
    RichText::new(text).strong().family(bold_family())
}

pub fn section_header(
    ui: &mut Ui,
    palette: &ColimaPalette,
    title: &str,
    right_content: impl FnOnce(&mut Ui),
) {
    ui.horizontal(|ui| {
        ui.label(
            heading_text(title)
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
    primary_button_enabled(ui, palette, label, true)
}

pub fn primary_button_enabled(
    ui: &mut Ui,
    palette: &ColimaPalette,
    label: &str,
    enabled: bool,
) -> Response {
    let btn = Button::new(RichText::new(label).strong().color(Color32::WHITE))
        .fill(palette.accent_button)
        .stroke(Stroke::new(1.0, palette.accent))
        .corner_radius(CornerRadius::same(ColimaMetrics::CONTROL_RADIUS))
        .min_size(Vec2::new(0.0, 26.0));
    let resp = ui.add_enabled(enabled, btn);
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

pub fn secondary_button(ui: &mut Ui, palette: &ColimaPalette, label: &str) -> Response {
    secondary_button_enabled(ui, palette, label, true)
}

pub fn secondary_button_enabled(
    ui: &mut Ui,
    palette: &ColimaPalette,
    label: &str,
    enabled: bool,
) -> Response {
    let btn = Button::new(RichText::new(label).color(palette.text_primary))
        .fill(palette.surface_elevated)
        .stroke(Stroke::new(1.0, palette.border_strong))
        .corner_radius(CornerRadius::same(ColimaMetrics::CONTROL_RADIUS))
        .min_size(Vec2::new(0.0, 26.0));
    let resp = ui.add_enabled(enabled, btn);
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

pub fn destructive_button(
    ui: &mut Ui,
    palette: &ColimaPalette,
    label: &str,
    prominent: bool,
) -> Response {
    destructive_button_enabled(ui, palette, label, prominent, true)
}

pub fn destructive_button_enabled(
    ui: &mut Ui,
    palette: &ColimaPalette,
    label: &str,
    prominent: bool,
    enabled: bool,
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
        .corner_radius(CornerRadius::same(ColimaMetrics::CONTROL_RADIUS))
        .min_size(Vec2::new(0.0, 26.0));
    let resp = ui.add_enabled(enabled, btn);
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

pub fn copy_button(
    ui: &mut Ui,
    palette: &ColimaPalette,
    id_salt: impl Hash + Debug,
    label: &str,
    text_to_copy: &str,
) -> bool {
    let id = ui.make_persistent_id(id_salt).with("copy_feedback");
    let now = ui.input(|i| i.time);
    let copied_at = ui.ctx().data(|d| d.get_temp::<f64>(id));
    let is_copied = copied_at.is_some_and(|t| now - t < 1.8);

    if is_copied {
        ui.ctx().request_repaint_after(Duration::from_millis(200));
    }

    let (btn_label, fill, border, text_color) = if is_copied {
        (
            "Copied ✓",
            palette.running_fill,
            palette.running_dot.gamma_multiply(0.45),
            palette.running_text,
        )
    } else {
        (
            label,
            palette.surface_elevated,
            palette.border_strong,
            palette.text_primary,
        )
    };

    let btn = Button::new(RichText::new(btn_label).size(12.0).color(text_color))
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(ColimaMetrics::CONTROL_RADIUS))
        .min_size(Vec2::new(0.0, 24.0));
    let resp = ui.add(btn);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if resp.clicked() {
        ui.ctx().copy_text(text_to_copy.to_string());
        ui.ctx().data_mut(|d| d.insert_temp(id, now));
        return true;
    }
    false
}

pub fn launchpad_tile(
    ui: &mut Ui,
    palette: &ColimaPalette,
    icon: UiIcon,
    title: &str,
    subtitle: &str,
    enabled: bool,
    disabled_tooltip: Option<&str>,
) -> Response {
    let width = ui.available_width().max(110.0);
    let desired = Vec2::new(width, 54.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(desired, sense);

    let (fill, border, title_color, sub_color, icon_tint) = if !enabled {
        (
            palette.surface_inset,
            palette.border,
            palette.text_muted,
            palette.text_muted,
            palette.text_muted,
        )
    } else if resp.hovered() || resp.has_focus() {
        (
            palette.surface_hover,
            palette.border_strong,
            palette.text_primary,
            palette.text_secondary,
            palette.accent_text,
        )
    } else {
        (
            palette.surface_elevated,
            palette.border_strong,
            palette.text_primary,
            palette.text_secondary,
            palette.accent_text,
        )
    };

    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(ColimaMetrics::CONTROL_RADIUS), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(ColimaMetrics::CONTROL_RADIUS),
        Stroke::new(if resp.has_focus() { 2.0 } else { 1.0 }, border),
        egui::StrokeKind::Inside,
    );

    let icon_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 10.0, rect.center().y - 11.0),
        Vec2::splat(22.0),
    );
    paint_icon(painter, icon_rect, icon, icon_tint);
    paint_focus_ring(ui, palette, rect, &resp, ColimaMetrics::CONTROL_RADIUS);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, title));

    let text_rect = Rect::from_min_max(
        Pos2::new(icon_rect.right() + 8.0, rect.top() + 8.0),
        Pos2::new(rect.right() - 10.0, rect.bottom() - 8.0),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(text_rect), |ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.add(
                egui::Label::new(RichText::new(title).strong().size(13.0).color(title_color))
                    .truncate()
                    .selectable(false),
            );
            ui.add(
                egui::Label::new(RichText::new(subtitle).size(11.0).color(sub_color))
                    .truncate()
                    .selectable(false),
            );
        });
    });

    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if !enabled
        && let Some(tip) = disabled_tooltip
    {
        return resp.on_hover_text(tip);
    }
    resp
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
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            ui.add(
                egui::Label::new(RichText::new(text).size(11.0).strong().color(text_color))
                    .selectable(false),
            );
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
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 3.5, dot);
                ui.add(
                    egui::Label::new(RichText::new(status.as_str()).size(11.0).strong().color(text))
                        .selectable(false),
                );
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
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 3.0, dot);
                ui.add(
                    egui::Label::new(RichText::new(state.label()).size(11.0).strong().color(text))
                        .selectable(false),
                );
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
    let (fill, text_color, border) = palette.chip_colors(tint);
    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(ColimaMetrics::PILL_RADIUS))
        .inner_margin(Margin::symmetric(7, 3))
        .show(ui, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            let mut rt = RichText::new(text).size(11.0).color(text_color);
            if monospaced {
                rt = rt.monospace();
            }
            ui.add(egui::Label::new(rt).selectable(false));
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
    let (accent, text_accent, fill) = match kind {
        NoticeKind::Error => (palette.destructive, palette.destructive, palette.destructive_fill),
        NoticeKind::Success => (palette.running_dot, palette.running_text, palette.running_fill),
    };

    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, accent.gamma_multiply(0.35)))
        .corner_radius(CornerRadius::same(ColimaMetrics::CONTROL_RADIUS))
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            let right_reserve = if show_copy { 148.0 } else { 84.0 };
            let msg_w = (ui.available_width() - right_reserve).max(80.0);
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(msg_w, 0.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        let prefix = match kind {
                            NoticeKind::Error => "!",
                            NoticeKind::Success => "✓",
                        };
                        ui.label(RichText::new(prefix).strong().color(text_accent));
                        ui.add(
                            egui::Label::new(
                                RichText::new(message).size(12.0).color(palette.text_primary),
                            )
                            .wrap(),
                        );
                    },
                );
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if secondary_button(ui, palette, "Dismiss").clicked() {
                        dismissed = true;
                    }
                    if show_copy {
                        copy_button(ui, palette, ("notice_copy", message), "Copy", message);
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
            let cmd_w = (ui.available_width() - 78.0).max(80.0);
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(cmd_w, 0.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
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
                    },
                );
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    copy_button(ui, palette, ("cmd_copy", command), "Copy", command);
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
                    heading_text(title)
                        .size(17.0)
                        .strong()
                        .color(palette.text_primary),
                );
                ui.add_space(6.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(message)
                            .size(13.0)
                            .color(palette.text_secondary),
                    )
                    .wrap(),
                );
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
        ui.set_min_height(74.0);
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
        ui.add(
            egui::Label::new(
                RichText::new(value)
                    .size(15.0)
                    .strong()
                    .monospace()
                    .color(palette.text_primary),
            )
            .truncate(),
        );
        if let Some(sub) = subtitle {
            ui.label(RichText::new(sub).size(11.0).color(palette.text_secondary));
        }
    });
}

#[allow(clippy::too_many_arguments)]
pub fn sparkline_chart_card(
    ui: &mut Ui,
    palette: &ColimaPalette,
    title: &str,
    badge_text: &str,
    values: &[f64],
    min_top: f64,
    unit: &str,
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
        let (rect, resp) = ui.allocate_exact_size(desired_size, Sense::hover());
        let painter = ui.painter();

        let max_val = values
            .iter()
            .copied()
            .fold(min_top, f64::max)
            .max(0.001);

        let left_pad = 54.0;
        let chart_rect = Rect::from_min_max(
            Pos2::new(rect.left() + left_pad, rect.top() + 8.0),
            Pos2::new(rect.right() - 6.0, rect.bottom() - 8.0),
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
                format!("{label_val:.1}{unit}"),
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

            // Explicit triangle-strip mesh so concave series fill cleanly without distortion.
            let fill_color = tint.gamma_multiply(0.18);
            let mut mesh = Mesh::default();
            for p in &points {
                mesh.vertices.push(Vertex {
                    pos: *p,
                    uv: Pos2::ZERO,
                    color: fill_color,
                });
                mesh.vertices.push(Vertex {
                    pos: Pos2::new(p.x, chart_rect.bottom()),
                    uv: Pos2::ZERO,
                    color: Color32::TRANSPARENT,
                });
            }
            for i in 0..(points.len() - 1) {
                let top_l = (i * 2) as u32;
                let bot_l = top_l + 1;
                let top_r = top_l + 2;
                let bot_r = top_l + 3;
                mesh.indices.extend_from_slice(&[top_l, top_r, bot_l, top_r, bot_r, bot_l]);
            }
            painter.add(egui::Shape::mesh(mesh));
            painter.add(egui::Shape::line(points.clone(), Stroke::new(2.0, tint)));

            if let Some(hover) = resp.hover_pos()
                && chart_rect.contains(hover)
            {
                let rel = ((hover.x - chart_rect.left()) / chart_rect.width().max(1.0))
                    .clamp(0.0, 1.0);
                let idx = ((rel * (count - 1) as f32).round() as usize).min(count - 1);
                let pt = points[idx];
                painter.line_segment(
                    [Pos2::new(pt.x, chart_rect.top()), Pos2::new(pt.x, chart_rect.bottom())],
                    Stroke::new(1.0, palette.border_strong),
                );
                painter.circle_filled(pt, 4.0, tint);
                painter.circle_stroke(pt, 5.5, Stroke::new(1.5, palette.surface));

                let tip_text = format!("{:.2}{unit}", values[idx]);
                let pill_w = (tip_text.len() as f32) * 7.0 + 12.0;
                let pill_x = pt.x.clamp(
                    chart_rect.left() + pill_w * 0.5,
                    chart_rect.right() - pill_w * 0.5,
                );
                let pill_rect = Rect::from_center_size(
                    Pos2::new(pill_x, chart_rect.top() + 8.0),
                    Vec2::new(pill_w, 18.0),
                );
                painter.rect_filled(
                    pill_rect,
                    CornerRadius::same(ColimaMetrics::PILL_RADIUS),
                    palette.surface_elevated,
                );
                painter.rect_stroke(
                    pill_rect,
                    CornerRadius::same(ColimaMetrics::PILL_RADIUS),
                    Stroke::new(1.0, palette.border_strong),
                    egui::StrokeKind::Inside,
                );
                painter.text(
                    pill_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    tip_text,
                    FontId::new(10.5, FontFamily::Monospace),
                    palette.text_primary,
                );
            }
        } else {
            if let Some(&v) = values.first() {
                let norm = (v / max_val).clamp(0.0, 1.0) as f32;
                let pt = Pos2::new(
                    chart_rect.center().x,
                    chart_rect.bottom() - norm * chart_rect.height(),
                );
                painter.circle_filled(pt, 3.5, tint);
            }
            painter.text(
                chart_rect.center(),
                egui::Align2::CENTER_CENTER,
                "Collecting samples…",
                FontId::proportional(11.5),
                palette.text_muted,
            );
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
                    let resp = ui.add(btn);
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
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
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    right_actions(ui);
                    let rem_w = ui.available_width().max(60.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(rem_w, 22.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            for c in [
                                Color32::from_rgb(0xFF, 0x5F, 0x56),
                                Color32::from_rgb(0xFF, 0xBD, 0x2E),
                                Color32::from_rgb(0x27, 0xC9, 0x3F),
                            ] {
                                let (rect, _) =
                                    ui.allocate_exact_size(Vec2::splat(9.0), Sense::hover());
                                ui.painter().circle_filled(rect.center(), 4.0, c);
                            }
                            ui.add_space(4.0);
                            if is_streaming {
                                status_pill(
                                    ui,
                                    "LIVE",
                                    palette.running_text,
                                    palette.running_fill,
                                    palette.running_dot.gamma_multiply(0.3),
                                );
                            }
                            ui.add(
                                egui::Label::new(
                                    RichText::new(title)
                                        .monospace()
                                        .size(11.5)
                                        .color(palette.console_title_text),
                                )
                                .truncate(),
                            )
                            .on_hover_text(title);
                        },
                    );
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
