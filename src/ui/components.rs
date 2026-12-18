use std::f32::consts::TAU;
use std::fmt::Debug;
use std::hash::Hash;
use std::time::Duration;

use egui::epaint::{Mesh, Vertex};
use egui::widget_style::WidgetState;
use egui::{
    Align, Align2, Button, Color32, ColorImage, CornerRadius, CursorIcon, DragValue, FontFamily,
    FontId, Frame, Key, Layout, Margin, Pos2, Rect, Response, RichText, Sense, Stroke, TextEdit,
    TextureHandle, TextureOptions, Ui, Vec2,
};

use crate::core::theme::{bold_family, mono_semibold_family, ColimaMetrics, ColimaPalette, Weight};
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
    Cube,
    Drive,
    Cpu,
    Memory,
    Sliders,
    Search,
    Trash,
    Minus,
    Filter,
    Activity,
    Alert,
    CheckCircle,
}

impl UiIcon {
    /// Keep each resource and its shortcuts recognizable across views.
    pub fn tint(self, palette: &ColimaPalette) -> Color32 {
        match self {
            Self::Memory | Self::Layers | Self::Moon => palette.memory_tint,
            Self::Drive | Self::Sliders | Self::Sun => palette.disk_tint,
            Self::Cube | Self::Boxes => palette.accent_cyan,
            Self::Stop => palette.stopped_dot,
            _ => palette.accent,
        }
    }
}

pub fn paint_icon(painter: &egui::Painter, rect: Rect, icon: UiIcon, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.27;
    let stroke = Stroke::new(1.5, color);

    match icon {
        UiIcon::Cpu => {
            let chip = Rect::from_center_size(c, Vec2::splat(1.8 * r));
            painter.rect_stroke(chip, 2, stroke, egui::StrokeKind::Middle);
            painter.rect_stroke(chip.shrink(r * 0.49), 1, stroke, egui::StrokeKind::Middle);
            for i in [-0.48, 0.0, 0.48] {
                for side in [-1.0, 1.0] {
                    let a = r * side * 0.9;
                    let b = r * side * 1.25;
                    painter.line_segment([c + Vec2::new(i * r, a), c + Vec2::new(i * r, b)], stroke);
                    painter.line_segment([c + Vec2::new(a, i * r), c + Vec2::new(b, i * r)], stroke);
                }
            }
        }
        UiIcon::Memory => {
            let ram = Rect::from_center_size(c, Vec2::new(2.7 * r, 1.6 * r));
            painter.rect_stroke(ram, 2, stroke, egui::StrokeKind::Middle);
            for i in [-0.66, 0.0, 0.66] {
                painter.line_segment([c + Vec2::new(i * r, -0.3 * r), c + Vec2::new(i * r, 0.25 * r)], stroke);
                let pin = c + Vec2::new(i * r, 0.8 * r);
                painter.line_segment([pin, pin + Vec2::new(0.0, 2.0)], stroke);
            }
        }
        UiIcon::Refresh => {
            // Ring drawn clockwise from 3 o'clock to about 1:30, ending in a square-cornered arrowhead.
            let sweep = TAU * 0.88;
            let mut ring: Vec<Pos2> = (0..=40).map(|i| c + r * Vec2::angled(sweep * i as f32 / 40.0)).collect();
            let tip = c + Vec2::new(r, -r * 0.44);
            ring.push(tip);
            round_line(painter, ring, stroke);
            round_line(painter, vec![c + Vec2::new(r, -r), tip, c + Vec2::new(r * 0.44, -r * 0.44)], stroke);
        }
        UiIcon::Settings => {
            // 8-tooth gear closed contour + inner axle ring.
            let teeth = 8;
            let outer_r = r * 1.02;
            let inner_r = r * 0.72;
            let mut pts = Vec::with_capacity(teeth * 4);
            for i in 0..teeth {
                let base = (i as f32) * (TAU / teeth as f32);
                let step = TAU / (teeth as f32 * 4.0);
                let a0 = base - step * 0.7;
                let a1 = base + step * 0.7;
                let a2 = base + step * 1.3;
                let a3 = base + step * 2.7;
                pts.push(Pos2::new(c.x + outer_r * a0.cos(), c.y + outer_r * a0.sin()));
                pts.push(Pos2::new(c.x + outer_r * a1.cos(), c.y + outer_r * a1.sin()));
                pts.push(Pos2::new(c.x + inner_r * a2.cos(), c.y + inner_r * a2.sin()));
                pts.push(Pos2::new(c.x + inner_r * a3.cos(), c.y + inner_r * a3.sin()));
            }
            painter.add(egui::Shape::closed_line(pts, stroke));
            painter.circle_stroke(c, r * 0.34, stroke);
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
            let r = r * 1.4;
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
            // Mathematically closed crescent from intersection of outer circle (origin, R)
            // and cutout circle (center D, R2).
            let big_r = r * 0.9;
            let small_r = r * 0.74;
            let d_vec = Vec2::new(r * 0.42, -r * 0.28);
            let d = d_vec.length();
            let u = d_vec / d;
            let perp = Vec2::new(-u.y, u.x);
            let a = (big_r * big_r - small_r * small_r + d * d) / (2.0 * d);
            let h = (big_r * big_r - a * a).max(0.0).sqrt();
            let p1 = c + u * a + perp * h;
            let p2 = c + u * a - perp * h;

            let outer_start = (p1 - c).angle();
            let mut outer_end = (p2 - c).angle();
            while outer_end <= outer_start {
                outer_end += TAU;
            }
            let mid_angle = (outer_start + outer_end) * 0.5;
            if Vec2::new(mid_angle.cos(), mid_angle.sin()).dot(u) > 0.0 {
                outer_end -= TAU;
            }
            let mut pts = Vec::with_capacity(36);
            let steps = 18;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let ang = outer_start + (outer_end - outer_start) * t;
                pts.push(c + Vec2::new(ang.cos(), ang.sin()) * big_r);
            }
            let cut_c = c + d_vec;
            let in_start = (p2 - cut_c).angle();
            let mut in_end = (p1 - cut_c).angle();
            while in_end <= in_start {
                in_end += TAU;
            }
            let in_mid = (in_start + in_end) * 0.5;
            if Vec2::new(in_mid.cos(), in_mid.sin()).dot(u) > 0.0 {
                in_end -= TAU;
            }
            for i in 1..steps {
                let t = i as f32 / steps as f32;
                let ang = in_start + (in_end - in_start) * t;
                pts.push(cut_c + Vec2::new(ang.cos(), ang.sin()) * small_r);
            }
            painter.add(egui::Shape::closed_line(pts, stroke));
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
        UiIcon::Cube => {
            let top = Pos2::new(c.x, c.y - r);
            let left = Pos2::new(c.x - r * 0.87, c.y - r * 0.5);
            let right = Pos2::new(c.x + r * 0.87, c.y - r * 0.5);
            let mid = Pos2::new(c.x, c.y);
            let bl = Pos2::new(c.x - r * 0.87, c.y + r * 0.5);
            let br = Pos2::new(c.x + r * 0.87, c.y + r * 0.5);
            let bottom = Pos2::new(c.x, c.y + r);
            painter.add(egui::Shape::closed_line(vec![top, right, br, bottom, bl, left], stroke));
            painter.add(egui::Shape::line(vec![left, mid, right], stroke));
            painter.line_segment([mid, bottom], stroke);
        }
        UiIcon::Drive => {
            let body = Rect::from_center_size(c, Vec2::new(r * 2.2, r * 1.2));
            painter.rect_stroke(body, CornerRadius::same(2), stroke, egui::StrokeKind::Middle);
            painter.line_segment(
                [Pos2::new(body.left(), c.y), Pos2::new(body.right(), c.y)],
                stroke,
            );
            painter.circle_filled(Pos2::new(body.right() - r * 0.45, c.y + r * 0.3), 1.0, color);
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
        UiIcon::Search => {
            let lens_c = c - Vec2::splat(r * 0.14);
            let lens_r = r * 0.58;
            painter.circle_stroke(lens_c, lens_r, stroke);
            let dir = Vec2::splat(std::f32::consts::FRAC_1_SQRT_2);
            painter.line_segment(
                [lens_c + dir * lens_r, c + Vec2::splat(r * 0.82)],
                stroke,
            );
        }
        UiIcon::Trash => {
            painter.line_segment(
                [Pos2::new(c.x - r * 0.82, c.y - r * 0.52), Pos2::new(c.x + r * 0.82, c.y - r * 0.52)],
                stroke,
            );
            let handle = Rect::from_min_max(
                Pos2::new(c.x - r * 0.32, c.y - r * 0.85),
                Pos2::new(c.x + r * 0.32, c.y - r * 0.52),
            );
            painter.rect_stroke(handle, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
            let body = vec![
                Pos2::new(c.x - r * 0.62, c.y - r * 0.52),
                Pos2::new(c.x - r * 0.48, c.y + r * 0.85),
                Pos2::new(c.x + r * 0.48, c.y + r * 0.85),
                Pos2::new(c.x + r * 0.62, c.y - r * 0.52),
            ];
            painter.add(egui::Shape::line(body, stroke));
            for dx in [-r * 0.2, r * 0.2] {
                painter.line_segment(
                    [Pos2::new(c.x + dx, c.y - r * 0.2), Pos2::new(c.x + dx * 0.85, c.y + r * 0.55)],
                    stroke,
                );
            }
        }
        UiIcon::Minus => {
            painter.line_segment(
                [Pos2::new(c.x - r * 0.75, c.y), Pos2::new(c.x + r * 0.75, c.y)],
                stroke,
            );
        }
        UiIcon::Filter => {
            for (dy, half_w) in [(-r * 0.52, r * 0.85), (0.0, r * 0.55), (r * 0.52, r * 0.28)] {
                painter.line_segment(
                    [Pos2::new(c.x - half_w, c.y + dy), Pos2::new(c.x + half_w, c.y + dy)],
                    stroke,
                );
            }
        }
        UiIcon::Activity => {
            let pts = vec![
                Pos2::new(c.x - r * 0.9, c.y),
                Pos2::new(c.x - r * 0.38, c.y),
                Pos2::new(c.x - r * 0.14, c.y - r * 0.68),
                Pos2::new(c.x + r * 0.18, c.y + r * 0.68),
                Pos2::new(c.x + r * 0.42, c.y),
                Pos2::new(c.x + r * 0.9, c.y),
            ];
            painter.add(egui::Shape::line(pts, stroke));
        }
        UiIcon::Alert => {
            painter.circle_stroke(c, r, stroke);
            painter.line_segment(
                [Pos2::new(c.x, c.y - r * 0.5), Pos2::new(c.x, c.y + r * 0.1)],
                stroke,
            );
            painter.circle_filled(Pos2::new(c.x, c.y + r * 0.5), 1.2, color);
        }
        UiIcon::CheckCircle => {
            painter.circle_stroke(c, r, stroke);
            painter.add(egui::Shape::line(
                vec![
                    Pos2::new(c.x - r * 0.45, c.y + r * 0.02),
                    Pos2::new(c.x - r * 0.1, c.y + r * 0.36),
                    Pos2::new(c.x + r * 0.5, c.y - r * 0.35),
                ],
                stroke,
            ));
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
    icon_button_sized(ui, palette, icon, tooltip, enabled, tint, 30.0)
}

/// Compact 28x28px icon button for dense rows.
pub fn compact_icon_button(
    ui: &mut Ui,
    palette: &ColimaPalette,
    icon: UiIcon,
    tooltip: &str,
    enabled: bool,
    tint: Option<Color32>,
) -> Response {
    icon_button_sized(ui, palette, icon, tooltip, enabled, tint, 28.0)
}

fn icon_button_sized(
    ui: &mut Ui,
    palette: &ColimaPalette,
    icon: UiIcon,
    tooltip: &str,
    enabled: bool,
    tint: Option<Color32>,
    size: f32,
) -> Response {
    let desired = Vec2::splat(size);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(desired, sense);

    // Borderless toolbar style: the icon alone at rest, rounded fill on hover.
    let (fill, border, fg) = if !enabled {
        (Color32::TRANSPARENT, Color32::TRANSPARENT, palette.disabled_text)
    } else if let Some(t) = tint {
        let base_fill = t.gamma_multiply(if resp.hovered() { 0.24 } else { 0.14 });
        let stroke_col = t.gamma_multiply(if resp.hovered() { 0.55 } else { 0.3 });
        let (_, chip_fg, _) = palette.chip_colors(Some(t));
        (base_fill, stroke_col, chip_fg)
    } else if resp.hovered() || resp.has_focus() {
        (palette.surface_hover, Color32::TRANSPARENT, palette.text_primary)
    } else {
        (Color32::TRANSPARENT, Color32::TRANSPARENT, palette.text_secondary)
    };

    let painter = ui.painter();
    if fill != Color32::TRANSPARENT {
        painter.rect_filled(rect, CornerRadius::same(ColimaMetrics::TILE_RADIUS), fill);
    }
    if border != Color32::TRANSPARENT {
        painter.rect_stroke(
            rect,
            CornerRadius::same(ColimaMetrics::TILE_RADIUS),
            Stroke::new(1.0, border),
            egui::StrokeKind::Inside,
        );
    }
    let pad = if size <= 30.0 { 3.0 } else { 5.0 };
    paint_icon(painter, rect.shrink(pad), icon, fg);
    paint_focus_ring(ui, palette, rect, &resp, ColimaMetrics::TILE_RADIUS);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tooltip));

    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.on_hover_text(tooltip)
}

/// One small texture per appearance. Resizing the window only stretches the
/// texture, leaving the corner radius and the controls in screen points.
pub fn paint_sky(ui: &Ui, palette: &ColimaPalette, rect: Rect, opacity: f32) {
    let ctx = ui.ctx();
    let key = egui::Id::NULL.with(("colima_sky", palette.is_dark));
    let cached = ctx.data(|d| d.get_temp::<TextureHandle>(key));
    let texture = cached.unwrap_or_else(|| {
        const W: usize = 320;
        const H: usize = 128;
        let mut pixels = Vec::with_capacity(W * H * 4);
        for row in 0..H {
            for col in 0..W {
                let color = palette.sky_color(col as f32 / (W - 1) as f32, row as f32 / (H - 1) as f32);
                pixels.extend_from_slice(&color.to_array());
            }
        }
        let image = ColorImage::from_rgba_unmultiplied([W, H], &pixels);
        let handle = ctx.load_texture("colima_sky", image, TextureOptions::LINEAR);
        ctx.data_mut(|d| d.insert_temp(key, handle.clone()));
        handle
    });
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let sky = egui::epaint::RectShape::filled(rect, 28, Color32::WHITE.gamma_multiply(opacity));
    ui.painter().add(sky.with_texture(texture.id(), uv));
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
    tint: Option<Color32>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let fill = tint.map_or(palette.surface, |t| palette.tinted_surface(t));
    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, palette.glass_edge()))
        .corner_radius(CornerRadius::same(ColimaMetrics::CARD_RADIUS))
        .shadow(palette.card_shadow())
        .inner_margin(Margin::same(padding))
        .show(ui, add_contents)
        .inner
}

/// Flat inset panel for content that already sits inside a card: no shadow, no nested card look.
pub fn inset_tile<R>(
    ui: &mut Ui,
    palette: &ColimaPalette,
    padding: i8,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    Frame::new()
        .fill(palette.surface_inset)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(CornerRadius::same(ColimaMetrics::TILE_RADIUS))
        .inner_margin(Margin::same(padding))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add_contents(ui)
        })
        .inner
}

/// Text in the heading font (SF Pro Bold).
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
            RichText::new(title)
                .size(15.0)
                .family(Weight::SemiBold.family())
                .color(palette.text_primary),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            right_content(ui);
        });
    });
}

/// Standard control height (macOS-sized buttons, inputs and tabs).
pub const BUTTON_HEIGHT: f32 = ColimaMetrics::CONTROL_HEIGHT;
pub const PAGE_HEADER: Margin = Margin {
    left: ColimaMetrics::PAGE_MARGIN_X as i8,
    right: ColimaMetrics::PAGE_MARGIN_X as i8,
    top: 28, // Keep actions below the draggable title strip.
    bottom: 0,
};
pub const PAGE_BODY: Margin = Margin { top: 0, bottom: 24, ..PAGE_HEADER };

/// A single line with the full identifier available even in a narrow window.
pub fn bounded_label(ui: &mut Ui, style: RichText, max_width: f32) {
    let text = style.text().to_owned();
    ui.scope(|ui| {
        ui.set_max_width(max_width.max(0.0));
        ui.add(egui::Label::new(style).truncate()).on_hover_text(text);
    });
}

/// Darken solid buttons on interaction so their white labels retain contrast.
fn state_fill(fill: Color32, label: Color32, state: WidgetState) -> Color32 {
    let mix = match state {
        WidgetState::Hovered => 0.1,
        WidgetState::Active => 0.2,
        WidgetState::Inactive | WidgetState::Noninteractive => 0.0,
    };
    let target = if label == Color32::WHITE { Color32::BLACK } else { label };
    fill.lerp_to_gamma(target, mix)
}

/// Adds a button `height` tall with a state-following fill, a focus ring and the pointing-hand
/// cursor. `Button::fill` would pin one fill for every state, so the fills go on the scope's
/// per-state visuals. egui aligns the label of a `min_size` button by the parent layout (to the
/// top in top-aligned rows), so vertical padding sets the height instead.
#[allow(clippy::too_many_arguments)]
fn add_button_at_height(
    ui: &mut Ui,
    palette: &ColimaPalette,
    label: &str,
    font: FontId,
    text_color: Color32,
    fill: Color32,
    stroke: Stroke,
    radius: u8,
    height: f32,
    enabled: bool,
) -> Response {
    // Disabled controls use the legible neutral pair instead of a dimmed brand fill.
    let (fill, text_color, stroke) = if enabled {
        (fill, text_color, stroke)
    } else {
        (
            palette.disabled_fill,
            palette.disabled_text,
            Stroke::new(1.0, palette.disabled_border),
        )
    };
    let row = ui.ctx().fonts_mut(|f| f.row_height(&font));
    let resp = ui
        .scope(|ui| {
            ui.spacing_mut().button_padding.y = ((height - row) / 2.0).max(0.0);
            let w = &mut ui.visuals_mut().widgets;
            for (visuals, state) in [
                (&mut w.noninteractive, WidgetState::Noninteractive),
                (&mut w.inactive, WidgetState::Inactive),
                (&mut w.hovered, WidgetState::Hovered),
                (&mut w.active, WidgetState::Active),
            ] {
                visuals.weak_bg_fill = state_fill(fill, text_color, state);
                visuals.bg_stroke = stroke;
                visuals.expansion = 0.0;
            }
            let text = RichText::new(label).font(font).color(text_color);
            ui.add_enabled(enabled, Button::new(text).corner_radius(CornerRadius::same(radius)))
        })
        .inner;
    paint_focus_ring(ui, palette, resp.rect, &resp, radius);
    if resp.hovered() && enabled {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn button_font() -> FontId {
    FontId::new(13.0, Weight::Medium.family())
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
    add_button_at_height(
        ui,
        palette,
        label,
        button_font(),
        palette.on_accent,
        palette.accent_button,
        Stroke::NONE,
        ColimaMetrics::CONTROL_RADIUS,
        BUTTON_HEIGHT,
        enabled,
    )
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
    add_button_at_height(
        ui,
        palette,
        label,
        button_font(),
        palette.text_primary,
        palette.surface,
        Stroke::new(1.0, palette.border_strong),
        ColimaMetrics::CONTROL_RADIUS,
        BUTTON_HEIGHT,
        enabled,
    )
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
    let (fill, text_color) = if prominent {
        (palette.destructive_button, palette.on_destructive)
    } else {
        (palette.destructive_fill, palette.destructive)
    };
    add_button_at_height(
        ui,
        palette,
        label,
        button_font(),
        text_color,
        fill,
        Stroke::NONE,
        ColimaMetrics::CONTROL_RADIUS,
        BUTTON_HEIGHT,
        enabled,
    )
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

    let (btn_label, icon, fill, border, text_color) = if is_copied {
        (
            "Copied",
            UiIcon::Check,
            palette.running_fill,
            palette.running_dot.gamma_multiply(0.45),
            palette.running_text,
        )
    } else {
        (label, UiIcon::Copy, palette.surface, palette.border, palette.accent_text)
    };

    let font = FontId::new(12.5, Weight::Medium.family());
    let galley = ui.painter().layout_no_wrap(btn_label.to_string(), font, text_color);
    let icon_sz = 16.0;
    let width = 9.0 + icon_sz + 5.0 + galley.size().x + 10.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 26.0), Sense::click());
    let actual_fill = state_fill(fill, text_color, resp.widget_state());
    let capsule = CornerRadius::same(255);
    let painter = ui.painter();
    painter.rect_filled(rect, capsule, actual_fill);
    painter.rect_stroke(
        rect,
        capsule,
        Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 9.0 + icon_sz * 0.5, rect.center().y),
        Vec2::splat(icon_sz),
    );
    paint_icon(painter, icon_rect, icon, text_color);
    painter.galley(
        Pos2::new(rect.left() + 9.0 + icon_sz + 5.0, rect.center().y - galley.size().y / 2.0),
        galley,
        text_color,
    );
    paint_focus_ring(ui, palette, rect, &resp, ColimaMetrics::PILL_RADIUS);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, btn_label));
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let preview: String = text_to_copy.chars().take(80).collect();
    let ellipsis = if text_to_copy.chars().count() > 80 { "…" } else { "" };
    let resp = resp.on_hover_text(format!("Copies: {preview}{ellipsis}"));
    if resp.clicked() {
        ui.ctx().copy_text(text_to_copy.to_string());
        ui.ctx().data_mut(|d| d.insert_temp(id, now));
        return true;
    }
    false
}

/// Small pill used in console headers and command bars.
pub fn console_action_button(
    ui: &mut Ui,
    palette: &ColimaPalette,
    label: &str,
    enabled: bool,
) -> Response {
    let text_color = if enabled {
        palette.console_title_text
    } else {
        palette.disabled_text
    };
    let fill = if enabled { palette.surface_elevated } else { palette.disabled_fill };
    let border = palette.border;
    let font = FontId::new(12.5, Weight::Medium.family());
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, text_color);
    let width = (galley.size().x + 20.0).max(48.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 26.0), sense);
    let actual_fill = if enabled {
        state_fill(fill, text_color, resp.widget_state())
    } else {
        fill
    };
    let capsule = CornerRadius::same(255);
    let painter = ui.painter();
    painter.rect_filled(rect, capsule, actual_fill);
    painter.rect_stroke(
        rect,
        capsule,
        Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    painter.galley(rect.center() - galley.size() / 2.0, galley, text_color);
    paint_focus_ring(ui, palette, rect, &resp, ColimaMetrics::PILL_RADIUS);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/// Console copy button with a leading Copy/Check icon.
pub fn console_copy_button(
    ui: &mut Ui,
    palette: &ColimaPalette,
    id_salt: impl Hash + Debug,
    label: &str,
    text_to_copy: &str,
) -> bool {
    let id = ui.make_persistent_id(id_salt).with("console_copy_feedback");
    let now = ui.input(|i| i.time);
    let copied_at = ui.ctx().data(|d| d.get_temp::<f64>(id));
    let is_copied = copied_at.is_some_and(|t| now - t < 1.8);

    if is_copied {
        ui.ctx().request_repaint_after(Duration::from_millis(200));
    }

    let (btn_label, icon, fill, border, text_color) = if is_copied {
        (
            "Copied",
            UiIcon::Check,
            palette.running_fill,
            palette.running_dot.gamma_multiply(0.45),
            palette.running_text,
        )
    } else {
        (
            label,
            UiIcon::Copy,
            palette.surface_elevated,
            palette.border,
            palette.console_title_text,
        )
    };

    let font = FontId::new(12.5, Weight::Medium.family());
    let galley = ui.painter().layout_no_wrap(btn_label.to_string(), font, text_color);
    let icon_sz = 16.0;
    let width = 9.0 + icon_sz + 5.0 + galley.size().x + 10.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 26.0), Sense::click());
    let actual_fill = state_fill(fill, text_color, resp.widget_state());
    let capsule = CornerRadius::same(255);
    let painter = ui.painter();
    painter.rect_filled(rect, capsule, actual_fill);
    painter.rect_stroke(
        rect,
        capsule,
        Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 9.0 + icon_sz * 0.5, rect.center().y),
        Vec2::splat(icon_sz),
    );
    paint_icon(painter, icon_rect, icon, text_color);
    painter.galley(
        Pos2::new(rect.left() + 9.0 + icon_sz + 5.0, rect.center().y - galley.size().y / 2.0),
        galley,
        text_color,
    );
    paint_focus_ring(ui, palette, rect, &resp, ColimaMetrics::PILL_RADIUS);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, btn_label));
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

/// Secondary outlined button with a leading icon (for non-destructive lifecycle actions like Stop).
pub fn secondary_icon_button(
    ui: &mut Ui,
    palette: &ColimaPalette,
    icon: UiIcon,
    label: &str,
    enabled: bool,
) -> Response {
    let font = FontId::new(13.0, Weight::Medium.family());
    let text_color = if enabled {
        palette.text_primary
    } else {
        palette.disabled_text
    };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, text_color);
    let icon_sz = 20.0;
    let width = 12.0 + icon_sz + 6.0 + galley.size().x + 14.0;
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, BUTTON_HEIGHT), sense);
    let base_fill = palette.surface;
    let fill = if enabled {
        state_fill(base_fill, palette.text_primary, resp.widget_state())
    } else {
        palette.disabled_fill
    };
    let border = if !enabled {
        palette.disabled_border
    } else if resp.hovered() || resp.has_focus() {
        palette.control_border
    } else {
        palette.border_strong
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(ColimaMetrics::CONTROL_RADIUS), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(ColimaMetrics::CONTROL_RADIUS),
        Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 12.0 + icon_sz * 0.5, rect.center().y),
        Vec2::splat(icon_sz),
    );
    let icon_color = if enabled { palette.chip_colors(Some(icon.tint(palette))).1 } else { text_color };
    paint_icon(painter, icon_rect, icon, icon_color);
    painter.galley(
        Pos2::new(rect.left() + 12.0 + icon_sz + 6.0, rect.center().y - galley.size().y / 2.0),
        galley,
        text_color,
    );
    paint_focus_ring(ui, palette, rect, &resp, ColimaMetrics::CONTROL_RADIUS);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/// Compact 30px primary button for dense list/group rows.
pub fn compact_primary_button(
    ui: &mut Ui,
    palette: &ColimaPalette,
    label: &str,
    enabled: bool,
) -> Response {
    add_button_at_height(
        ui,
        palette,
        label,
        FontId::new(12.5, Weight::SemiBold.family()),
        palette.on_accent,
        palette.accent_button,
        Stroke::NONE,
        ColimaMetrics::TILE_RADIUS,
        28.0,
        enabled,
    )
}

/// Compact 30px secondary button for dense list/group rows.
pub fn compact_secondary_button(
    ui: &mut Ui,
    palette: &ColimaPalette,
    label: &str,
    enabled: bool,
) -> Response {
    add_button_at_height(
        ui,
        palette,
        label,
        FontId::new(12.5, Weight::Medium.family()),
        palette.text_primary,
        palette.surface,
        Stroke::new(1.0, palette.border_strong),
        ColimaMetrics::TILE_RADIUS,
        28.0,
        enabled,
    )
}

/// Subtle 30x30px destructive icon button that reveals danger styling on hover/focus.
pub fn destructive_icon_button(
    ui: &mut Ui,
    palette: &ColimaPalette,
    icon: UiIcon,
    tooltip: &str,
    enabled: bool,
) -> Response {
    let desired = Vec2::splat(30.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(desired, sense);

    let (fill, border, fg) = if !enabled {
        (
            palette.surface_inset,
            palette.border,
            palette.text_muted.gamma_multiply(0.5),
        )
    } else if resp.hovered() || resp.has_focus() {
        (
            palette.destructive_fill,
            palette.destructive.gamma_multiply(0.55),
            palette.destructive,
        )
    } else {
        (palette.surface, palette.border_strong, palette.text_secondary)
    };

    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(ColimaMetrics::TILE_RADIUS), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(ColimaMetrics::TILE_RADIUS),
        Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    paint_icon(painter, rect.shrink(4.0), icon, fg);
    paint_focus_ring(ui, palette, rect, &resp, ColimaMetrics::TILE_RADIUS);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tooltip));
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.on_hover_text(tooltip)
}

/// Custom-painted 18x18px checkbox with crisp border contrast in both Light and Dark modes.
pub fn styled_checkbox(
    ui: &mut Ui,
    palette: &ColimaPalette,
    checked: &mut bool,
    label: &str,
    a11y_label: &str,
    enabled: bool,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let font = FontId::proportional(14.0);
    let galley = if label.is_empty() {
        None
    } else {
        Some(ui.painter().layout_no_wrap(
            label.to_string(),
            font,
            if enabled {
                palette.text_primary
            } else {
                palette.text_muted
            },
        ))
    };

    let box_size = 18.0;
    let desired = if let Some(ref g) = galley {
        Vec2::new(box_size + 8.0 + g.size().x, box_size.max(g.size().y).max(24.0))
    } else {
        Vec2::splat(20.0)
    };
    let (rect, mut resp) = ui.allocate_exact_size(desired, sense);
    if enabled && resp.clicked() {
        *checked = !*checked;
        resp.mark_changed();
    }

    let box_rect = Rect::from_min_size(
        Pos2::new(rect.left(), rect.center().y - box_size * 0.5),
        Vec2::splat(box_size),
    );
    let painter = ui.painter();
    let radius = CornerRadius::same(5);
    if *checked {
        let fill = if enabled {
            state_fill(palette.accent_button, palette.on_accent, resp.widget_state())
        } else {
            palette.accent_button.gamma_multiply(0.45)
        };
        painter.rect_filled(box_rect, radius, fill);
        paint_icon(painter, box_rect.shrink(2.0), UiIcon::Check, palette.on_accent);
    } else {
        let (fill, stroke_col) = if !enabled {
            (palette.surface_inset, palette.border)
        } else if resp.hovered() || resp.has_focus() {
            (palette.surface_hover, palette.accent)
        } else {
            (palette.surface, palette.control_border)
        };
        painter.rect_filled(box_rect, radius, fill);
        painter.rect_stroke(box_rect, radius, Stroke::new(1.5, stroke_col), egui::StrokeKind::Inside);
    }

    if let Some(g) = galley {
        let text_color = if enabled {
            palette.text_primary
        } else {
            palette.text_muted
        };
        painter.galley(
            Pos2::new(box_rect.right() + 8.0, rect.center().y - g.size().y * 0.5),
            g,
            text_color,
        );
    }

    paint_focus_ring(ui, palette, box_rect, &resp, 5);
    let accessible = if a11y_label.is_empty() { label } else { a11y_label };
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, *checked, accessible));
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if label.is_empty() && !a11y_label.is_empty() {
        resp.on_hover_text(a11y_label)
    } else {
        resp
    }
}

/// Consistent single-line form input with crisp border, inset fill, and padding.
pub fn styled_text_input(
    ui: &mut Ui,
    palette: &ColimaPalette,
    text: &mut String,
    hint: &str,
    width: f32,
    monospace: bool,
) -> Response {
    ui.scope(|ui| {
        ui.visuals_mut().extreme_bg_color = palette.surface_inset;
        ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0, palette.control_border);
        ui.visuals_mut().widgets.hovered.bg_stroke = Stroke::new(1.25, palette.accent);
        ui.visuals_mut().selection.stroke = Stroke::new(2.0, palette.accent);
        let mut edit = TextEdit::singleline(text)
            .hint_text(hint)
            .margin(Margin::symmetric(12, 8))
            .desired_width(width);
        if monospace {
            edit = edit.font(egui::TextStyle::Monospace);
        }
        ui.add(edit)
    })
    .inner
}

/// Fixed-width search/filter input with leading search icon and trailing clear button.
/// Uses an internal left-to-right layout so it works safely inside `right_to_left` headers.
pub fn search_input(
    ui: &mut Ui,
    palette: &ColimaPalette,
    text: &mut String,
    hint: &str,
    width: f32,
    on_card: bool,
) -> (Response, bool) {
    let fill = if on_card {
        palette.surface_inset
    } else {
        palette.surface
    };
    let focus_state_id = ui.make_persistent_id(("search_input_focus", hint, on_card));
    let was_focused = ui.ctx().data(|d| d.get_temp::<bool>(focus_state_id).unwrap_or(false));
    let stroke = if was_focused {
        Stroke::new(2.0, palette.accent)
    } else {
        Stroke::new(1.0, palette.border_strong)
    };

    let mut edit_resp: Option<Response> = None;
    let mut cleared = false;

    Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(ColimaMetrics::CONTROL_RADIUS))
        .inner_margin(Margin::symmetric(10, 0))
        .show(ui, |ui| {
            ui.set_width((width - 20.0).max(80.0));
            ui.set_height(BUTTON_HEIGHT);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                paint_icon(ui.painter(), icon_rect, UiIcon::Search, palette.text_muted);

                let clear_reserve = if text.is_empty() { 0.0 } else { 28.0 };
                let edit_w = (ui.available_width() - clear_reserve).max(40.0);
                let resp = ui.add_sized(
                    Vec2::new(edit_w, BUTTON_HEIGHT - 4.0),
                    TextEdit::singleline(text)
                        .hint_text(hint)
                        .frame(Frame::NONE)
                        .align(Align2::LEFT_CENTER),
                );
                let is_focused = resp.has_focus();
                let escaped = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Escape));
                if escaped && !text.is_empty() {
                    cleared = true;
                }
                edit_resp = Some(resp);
                ui.ctx().data_mut(|d| d.insert_temp(focus_state_id, is_focused));

                if !text.is_empty() {
                    let (btn_rect, btn_resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                    if btn_resp.hovered() || btn_resp.has_focus() {
                        ui.painter().rect_filled(
                            btn_rect,
                            CornerRadius::same(6),
                            palette.surface_hover,
                        );
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    paint_icon(
                        ui.painter(),
                        btn_rect.shrink(3.0),
                        UiIcon::Close,
                        palette.text_secondary,
                    );
                    paint_focus_ring(ui, palette, btn_rect, &btn_resp, 6);
                    btn_resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Clear filter"));
                    if btn_resp.on_hover_text("Clear filter").clicked() {
                        cleared = true;
                    }
                }
            });
        });

    if cleared {
        text.clear();
        ui.ctx().request_repaint();
    }
    let resp = edit_resp.expect("search_input edit response");
    let changed = resp.changed() || cleared;
    (resp, changed)
}

/// Numeric stepper combining `[-]`, a styled `DragValue`, and `[+]` for compute allocations.
#[allow(clippy::too_many_arguments)]
pub fn stepper_u32(
    ui: &mut Ui,
    palette: &ColimaPalette,
    value: &mut u32,
    range: std::ops::RangeInclusive<u32>,
    step: u32,
    suffix: &str,
    field_name: &str,
    label_id: egui::Id,
) {
    let min_v = *range.start();
    let max_v = *range.end();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let can_dec = *value > min_v;
        if stepper_step_button(
            ui,
            palette,
            UiIcon::Minus,
            &format!("Decrease {field_name}"),
            can_dec,
        )
        .clicked()
        {
            *value = value.saturating_sub(step).max(min_v);
        }

        ui.scope(|ui| {
            ui.visuals_mut().widgets.inactive.weak_bg_fill = palette.surface_inset;
            ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0, palette.control_border);
            ui.visuals_mut().widgets.hovered.bg_stroke = Stroke::new(1.25, palette.accent);
            ui.spacing_mut().interact_size = Vec2::new(82.0, 28.0);
            ui.add(
                DragValue::new(value)
                    .range(range.clone())
                    .speed(step as f64)
                    .suffix(suffix),
            )
            .labelled_by(label_id);
        });

        let can_inc = *value < max_v;
        if stepper_step_button(
            ui,
            palette,
            UiIcon::Plus,
            &format!("Increase {field_name}"),
            can_inc,
        )
        .clicked()
        {
            *value = value.saturating_add(step).min(max_v);
        }
    });
}

fn stepper_step_button(
    ui: &mut Ui,
    palette: &ColimaPalette,
    icon: UiIcon,
    tooltip: &str,
    enabled: bool,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(28.0), sense);
    let (fill, border, fg) = if !enabled {
        (
            palette.surface_inset,
            palette.border,
            palette.text_muted.gamma_multiply(0.45),
        )
    } else if resp.hovered() || resp.has_focus() {
        (palette.surface_hover, palette.control_border, palette.text_primary)
    } else {
        (palette.surface, palette.border_strong, palette.text_secondary)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(ColimaMetrics::TILE_RADIUS), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(ColimaMetrics::TILE_RADIUS),
        Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    paint_icon(painter, rect.shrink(4.0), icon, fg);
    paint_focus_ring(ui, palette, rect, &resp, ColimaMetrics::TILE_RADIUS);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tooltip));
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.on_hover_text(tooltip)
}

/// Launchpad tile: icon top-left, subtle chevron top-right, SemiBold title and truncated subtitle below.
pub fn launchpad_tile(
    ui: &mut Ui,
    palette: &ColimaPalette,
    icon: UiIcon,
    title: &str,
    subtitle: &str,
    enabled: bool,
    disabled_tooltip: Option<&str>,
) -> Response {
    let desired = Vec2::new(ui.available_width(), TILE_HEIGHT);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(desired, sense);

    let tint = icon.tint(palette);
    let (_, foreground, _) = palette.chip_colors(Some(tint));
    let highlighted = enabled && (resp.hovered() || resp.has_focus());
    let fill = if enabled {
        let strength = if palette.is_dark { 0.19 } else { 0.25 };
        palette.surface.lerp_to_gamma(tint, strength + if highlighted { 0.06 } else { 0.0 })
    } else {
        palette.surface_inset
    };
    let border = if highlighted {
        tint
    } else {
        Color32::TRANSPARENT
    };
    let (title_color, sub_color, icon_color) = if enabled {
        (palette.text_primary, palette.text_secondary, foreground)
    } else {
        (palette.text_muted, palette.text_muted, palette.text_muted.lerp_to_gamma(tint, 0.55))
    };
    let painter = ui.painter();
    let radius = CornerRadius::same(ColimaMetrics::TILE_RADIUS);
    painter.rect_filled(rect, radius, fill);
    painter.rect_stroke(rect, radius, Stroke::new(1.0, border), egui::StrokeKind::Inside);

    let icon_rect = Rect::from_min_size(rect.min + Vec2::new(11.0, 8.0), Vec2::splat(27.0));
    painter.circle_filled(icon_rect.center(), 13.5, palette.surface_elevated);
    paint_icon(painter, icon_rect.shrink(2.0), icon, icon_color);

    if enabled {
        let chev_rect = Rect::from_center_size(
            Pos2::new(rect.right() - 18.0, icon_rect.center().y),
            Vec2::splat(14.0),
        );
        paint_icon(painter, chev_rect, UiIcon::ChevronRight, foreground);
    }

    let text_x = rect.left() + 12.0;
    let max_text_w = (rect.width() - 24.0).max(40.0);
    let mut title_job = egui::text::LayoutJob::single_section(
        title.to_string(),
        egui::TextFormat::simple(FontId::new(14.5, Weight::SemiBold.family()), title_color),
    );
    title_job.wrap = egui::text::TextWrapping {
        max_width: max_text_w,
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    let title_galley = painter.fonts_mut(|f| f.layout_job(title_job));
    painter.galley(Pos2::new(text_x, rect.top() + 39.0), title_galley, title_color);

    let mut sub_job = egui::text::LayoutJob::single_section(
        subtitle.to_string(),
        egui::TextFormat::simple(FontId::proportional(12.0), sub_color),
    );
    sub_job.wrap = egui::text::TextWrapping {
        max_width: max_text_w,
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    let sub_galley = painter.fonts_mut(|f| f.layout_job(sub_job));
    let truncated = sub_galley.elided;
    painter.galley(Pos2::new(text_x, rect.top() + 58.0), sub_galley, sub_color);

    paint_focus_ring(ui, palette, rect, &resp, ColimaMetrics::TILE_RADIUS);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, title));
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    match (enabled, disabled_tooltip) {
        (false, Some(tip)) => resp.on_hover_text(tip),
        _ if truncated => resp.on_hover_text(subtitle),
        _ => resp,
    }
}

/// Height of the launchpad tiles.
pub const TILE_HEIGHT: f32 = 86.0;

/// Letter-spaced all-caps caption ("VIRTUAL MACHINES", "DOCKER CONTEXT").
pub fn caption_text(text: &str, color: Color32) -> RichText {
    RichText::new(text).size(11.5).family(Weight::SemiBold.family()).extra_letter_spacing(0.6).color(color)
}

/// Filled primary button with a leading icon ("▶ Start VM").
/// The 29px navy square play/stop button of profile cards (sidebar and popover).
pub fn filled_icon_button(ui: &mut Ui, palette: &ColimaPalette, icon: UiIcon, label: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(29.0), Sense::click());
    let fill = state_fill(palette.accent_button, palette.on_accent, resp.widget_state());
    ui.painter().rect_filled(rect, CornerRadius::same(8), fill);
    paint_icon(ui.painter(), rect.shrink(3.0), icon, palette.on_accent);
    paint_focus_ring(ui, palette, rect, &resp, 8);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.on_hover_text(label)
}

pub fn primary_icon_button(
    ui: &mut Ui,
    palette: &ColimaPalette,
    icon: UiIcon,
    label: &str,
    enabled: bool,
) -> Response {
    let font = FontId::new(14.0, Weight::SemiBold.family());
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, palette.on_accent);
    let width = 20.0 + 12.0 + 10.0 + galley.size().x + 20.0;
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, BUTTON_HEIGHT), sense);
    let alpha = if enabled { 1.0 } else { 0.45 };
    let fill = state_fill(palette.accent_button, palette.on_accent, resp.widget_state());
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(ColimaMetrics::CONTROL_RADIUS),
        fill.gamma_multiply(alpha),
    );
    let icon_rect = Rect::from_center_size(Pos2::new(rect.left() + 26.0, rect.center().y), Vec2::splat(22.0));
    paint_icon(painter, icon_rect, icon, palette.on_accent);
    painter.galley(
        Pos2::new(rect.left() + 42.0, rect.center().y - galley.size().y / 2.0),
        galley,
        palette.on_accent,
    );
    paint_focus_ring(ui, palette, rect, &resp, ColimaMetrics::CONTROL_RADIUS);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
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
        .corner_radius(CornerRadius::same(ColimaMetrics::PILL_RADIUS))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            ui.spacing_mut().interact_size.y = 0.0;
            ui.add(
                egui::Label::new(RichText::new(text).size(12.0).family(Weight::Medium.family()).color(text_color))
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
        .corner_radius(CornerRadius::same(ColimaMetrics::PILL_RADIUS))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            ui.spacing_mut().interact_size.y = 15.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 3.0, dot);
                ui.add(
                    egui::Label::new(RichText::new(status.as_str()).size(12.0).family(Weight::Medium.family()).color(text))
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
        .corner_radius(CornerRadius::same(ColimaMetrics::PILL_RADIUS))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            ui.spacing_mut().interact_size.y = 15.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 3.0, dot);
                ui.add(
                    egui::Label::new(RichText::new(state.label()).size(12.0).family(Weight::Medium.family()).color(text))
                        .selectable(false),
                );
            });
        });
}

/// The active profile is also visible in the sidebar. Limit it to the space beside page actions.
pub fn profile_identifier(ui: &mut Ui, palette: &ColimaPalette, name: &str, width: f32) {
    let label = RichText::new(name).monospace().size(13.0).color(palette.text_secondary);
    bounded_label(ui, label, width);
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
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            ui.spacing_mut().interact_size.y = 0.0;
            // Match the status pill type scale.
            let mut rt = RichText::new(text).size(12.0).color(text_color);
            rt = if monospaced { rt.monospace() } else { rt.family(Weight::Medium.family()) };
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
                        let icon = match kind {
                            NoticeKind::Error => UiIcon::Alert,
                            NoticeKind::Success => UiIcon::CheckCircle,
                        };
                        let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                        paint_icon(ui.painter(), icon_rect, icon, text_accent);
                        ui.add(
                            egui::Label::new(
                                RichText::new(message).size(12.0).color(palette.text_primary),
                            )
                            .wrap(),
                        );
                    },
                );
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if compact_secondary_button(ui, palette, "Dismiss", true).clicked() {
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
    command_preview_box_inner(ui, palette, command, command, false);
}

pub fn command_preview_box_single_line(
    ui: &mut Ui,
    palette: &ColimaPalette,
    display_command: &str,
    copy_command: &str,
) {
    command_preview_box_inner(ui, palette, display_command, copy_command, true);
}

fn command_preview_box_inner(
    ui: &mut Ui,
    palette: &ColimaPalette,
    display_command: &str,
    copy_command: &str,
    single_line: bool,
) {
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
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.label(
                            RichText::new("$")
                                .monospace()
                                .strong()
                                .color(palette.console_info_text),
                        );
                        let cmd_rt = RichText::new(display_command)
                            .monospace()
                            .size(12.0)
                            .color(palette.console_body_text);
                        if single_line {
                            ui.add(egui::Label::new(cmd_rt).truncate())
                                .on_hover_text(copy_command);
                        } else {
                            ui.add(egui::Label::new(cmd_rt).wrap());
                        }
                    },
                );
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    console_copy_button(ui, palette, ("cmd_copy", copy_command), "Copy", copy_command);
                });
            });
        });
}

pub fn empty_state(
    ui: &mut Ui,
    palette: &ColimaPalette,
    icon: UiIcon,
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
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(48.0), Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(
                    rect,
                    CornerRadius::same(14),
                    tint.gamma_multiply(0.16),
                );
                painter.rect_stroke(
                    rect,
                    CornerRadius::same(14),
                    Stroke::new(1.0, tint.gamma_multiply(0.35)),
                    egui::StrokeKind::Inside,
                );
                paint_icon(painter, rect.shrink(11.0), icon, tint);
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

/// The gauge shows allocation relative to the host, independent of live CPU usage.
pub fn resource_gauge_card(
    ui: &mut Ui,
    palette: &ColimaPalette,
    icon: UiIcon,
    title: &str,
    value: &str,
    subtitle: &str,
    allocation: Option<f32>,
) {
    let padding = if ui.available_width() < 190.0 { 14 } else { 18 };
    let tint = icon.tint(palette);
    let (fill, foreground, _) = palette.chip_colors(Some(tint));
    Frame::new()
        .fill(palette.glass())
        .stroke(Stroke::new(1.0, palette.glass_edge()))
        .shadow(palette.card_shadow())
        .corner_radius(CornerRadius::same(ColimaMetrics::CARD_RADIUS))
        .inner_margin(Margin::same(padding))
        .show(ui, |ui| {
            let width = ui.available_width();
            ui.set_min_width(width);
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.spacing_mut().interact_size.y = 0.0;
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 14.0, palette.surface_elevated);
                paint_icon(ui.painter(), rect.shrink(2.0), icon, palette.text_primary);
                ui.add_space(8.0);
                ui.label(RichText::new(title).size(13.0).family(Weight::Medium.family())
                    .color(palette.text_primary));
                if let Some(fraction) = allocation {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        // Use the same cutoff on both cards, leaving room for "Memory" and "100%".
                        if width >= 146.0 {
                            let (ring, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                            let center = ring.center();
                            let track = fill.lerp_to_gamma(tint, 0.22);
                            ui.painter().circle_stroke(center, 8.0, Stroke::new(3.0, track));
                            draw_arc(ui.painter(), center, 8.0, -TAU / 4.0, fraction * TAU, Stroke::new(3.0, tint));
                            ui.add_space(4.0);
                        }
                        ui.label(RichText::new(format!("{}%", (fraction * 100.0).round() as i32))
                            .size(12.0).family(Weight::SemiBold.family()).color(foreground));
                    });
                }
            });
            ui.add_space(10.0);
            let style = RichText::new(value).size(26.0).family(Weight::Medium.family())
                .color(palette.text_primary);
            bounded_label(ui, style, width);
            ui.add_space(3.0);
            let style = RichText::new(subtitle).size(12.5).color(palette.text_secondary);
            bounded_label(ui, style, width);
        });
}

/// Polyline with round end caps (egui strokes end square).
fn round_line(painter: &egui::Painter, points: Vec<Pos2>, stroke: Stroke) {
    for end in [points[0], points[points.len() - 1]] {
        painter.circle_filled(end, stroke.width * 0.5, stroke.color);
    }
    painter.add(egui::Shape::line(points, stroke));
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
    let segments = 48;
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
    painter.add(egui::Shape::line(points.clone(), stroke));
    if stroke.width >= 3.0
        && let (Some(&first), Some(&last)) = (points.first(), points.last())
    {
        let cap_r = stroke.width * 0.5;
        painter.circle_filled(first, cap_r, stroke.color);
        painter.circle_filled(last, cap_r, stroke.color);
    }
}

pub fn stat_card(
    ui: &mut Ui,
    palette: &ColimaPalette,
    title: &str,
    value: &str,
    subtitle: Option<&str>,
    tint: Color32,
) {
    let (_, foreground, _) = palette.chip_colors(Some(tint));
    inset_tile(ui, palette, 14, |ui| {
        // `ui.columns` justifies its layout, which makes wrapped labels spread their glyphs.
        ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.label(RichText::new(title).size(12.0).family(Weight::SemiBold.family()).color(foreground));
        ui.add_space(6.0);
        // Wrap rather than truncate: values like "24.5MiB / 3.84GiB" must stay readable.
        ui.add(
            egui::Label::new(
                RichText::new(value).size(17.0).family(Weight::Medium.family()).color(palette.text_primary),
            )
            .wrap(),
        );
        if let Some(sub) = subtitle {
            ui.add_space(4.0);
            ui.label(RichText::new(sub).size(12.0).color(palette.text_secondary));
        }
        });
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
    inset_tile(ui, palette, 14, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(title)
                    .size(13.0)
                    .family(Weight::SemiBold.family())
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

        // Room for the widest axis label, the top one.
        let axis_font = FontId::new(12.0, FontFamily::Monospace);
        let left_pad = painter
            .layout_no_wrap(format!("{max_val:.1}{unit}"), axis_font.clone(), palette.text_muted)
            .size()
            .x
            + 10.0;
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
                axis_font.clone(),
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

                let tip = painter.layout_no_wrap(
                    format!("{:.2}{unit}", values[idx]),
                    FontId::new(12.0, FontFamily::Monospace),
                    palette.text_primary,
                );
                let pill_w = tip.size().x + 12.0;
                let pill_x = pt.x.clamp(
                    chart_rect.left() + pill_w * 0.5,
                    chart_rect.right() - pill_w * 0.5,
                );
                let pill_rect = Rect::from_center_size(
                    Pos2::new(pill_x, chart_rect.top() + 8.0),
                    Vec2::new(pill_w, tip.size().y + 4.0),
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
                painter.galley(pill_rect.center() - tip.size() / 2.0, tip, palette.text_primary);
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
                FontId::proportional(12.0),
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
        .fill(palette.sidebar_selected_fill)
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::same(3))
        .show(ui, |ui| {
            // The row height comes from interact_size, so set it before the row exists.
            ui.spacing_mut().interact_size.y = 26.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.spacing_mut().button_padding.x = 16.0;
                for &item in items {
                    let is_selected = *selected == item;
                    let (fill, color, weight) = if is_selected {
                        (palette.accent_button, palette.on_accent, Weight::SemiBold)
                    } else {
                        (Color32::TRANSPARENT, palette.text_secondary, Weight::Medium)
                    };
                    let label = label_fn(item);
                    let resp = add_button_at_height(
                        ui,
                        palette,
                        label,
                        FontId::new(13.0, weight.family()),
                        color,
                        fill,
                        Stroke::NONE,
                        ColimaMetrics::PILL_RADIUS,
                        26.0,
                        true,
                    );
                    resp.widget_info(|| {
                        egui::WidgetInfo::selected(egui::Role::RadioButton, true, is_selected, label)
                    });
                    if resp.clicked() {
                        *selected = item;
                        changed = true;
                    }
                }
            });
        });
    changed
}

/// macOS traffic-light colors on the console header.
pub const CONSOLE_DOTS: [Color32; 3] = [
    Color32::from_rgb(0xFF, 0x60, 0x64),
    Color32::from_rgb(0xFF, 0xBF, 0x46),
    Color32::from_rgb(0x38, 0xD9, 0x87),
];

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
                                CONSOLE_DOTS[0],
                                CONSOLE_DOTS[1],
                                CONSOLE_DOTS[2],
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
                                        .size(12.0)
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
    } else if trimmed.starts_with('$') {
        palette.console_info_text
    } else {
        palette.console_body_text
    };
    ui.add(
        egui::Label::new(
            RichText::new(line)
                .size(13.5)
                .family(mono_semibold_family())
                .color(color),
        )
        .wrap(),
    );
}

/// Published-port chip that opens the port in the browser; disabled while the container is stopped.
pub fn port_chip(
    ui: &mut Ui,
    palette: &ColimaPalette,
    port: &crate::models::container::PublishedPort,
    running: bool,
    height: f32,
) {
    let Some(url) = port.browser_url() else {
        return;
    };
    let (fill, fg, border) = if running {
        palette.chip_colors(Some(palette.accent))
    } else {
        (palette.surface_inset, palette.text_muted, palette.border)
    };
    let font = egui::FontId::monospace(12.0);
    let galley = ui.painter().layout_no_wrap(port.label(), font, fg);
    let icon_sz = 11.0;
    let width = 8.0 + galley.size().x + 4.0 + icon_sz + 7.0;
    let sense = if running { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), sense);
    let fill = if running && (resp.hovered() || resp.has_focus()) {
        fg.gamma_multiply(0.16)
    } else {
        fill
    };
    let painter = ui.painter();
    let radius = CornerRadius::same(ColimaMetrics::PILL_RADIUS);
    painter.rect_filled(rect, radius, fill);
    painter.rect_stroke(rect, radius, Stroke::new(1.0, border), egui::StrokeKind::Inside);
    painter.galley(
        Pos2::new(rect.left() + 8.0, rect.center().y - galley.size().y / 2.0),
        galley,
        fg,
    );
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.right() - 7.0 - icon_sz / 2.0, rect.center().y),
        Vec2::splat(icon_sz),
    );
    paint_icon(painter, icon_rect, UiIcon::ExternalLink, fg);
    paint_focus_ring(ui, palette, rect, &resp, ColimaMetrics::PILL_RADIUS);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, running, format!("Open {url}")));
    let resp = if running {
        resp.on_hover_text(&url)
    } else {
        resp.on_hover_text(format!("Start the container to open {url}"))
    };
    if running && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if resp.clicked() {
        let _ = open::that(&url);
    }
}
