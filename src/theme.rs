//! Colours and sizes.

use egui::Color32;

pub const BG: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);
pub const DISPLAY_BG: Color32 = Color32::from_rgb(0x2a, 0x2a, 0x2a);
pub const INPUT_BG: Color32 = Color32::from_rgb(0x1a, 0x1a, 0x1a);
pub const INPUT_BORDER: Color32 = Color32::from_rgb(0x5a, 0x5a, 0x5a);
pub const INPUT_FOCUS: Color32 = Color32::from_rgb(0x7a, 0x7a, 0x7a);
pub const TEXT: Color32 = Color32::WHITE;
pub const BUTTON: Color32 = Color32::from_rgb(0x3a, 0x3a, 0x3a);
pub const BUTTON_HOVER: Color32 = Color32::from_rgb(0x4a, 0x4a, 0x4a);
pub const BUTTON_PRESSED: Color32 = Color32::from_rgb(0x2a, 0x2a, 0x2a);
pub const MUTED: Color32 = Color32::from_rgb(0x8b, 0x94, 0x9e);
pub const GREEN: Color32 = Color32::from_rgb(0x2e, 0xa0, 0x43);
pub const AMBER: Color32 = Color32::from_rgb(0xd2, 0x99, 0x22);
pub const LINK: Color32 = Color32::from_rgb(0x79, 0xc0, 0xff);
pub const RED: Color32 = Color32::from_rgb(0xdc, 0x3c, 0x3c);
/// Open Parakeet's own accent: a parakeet green.
pub const ACCENT: Color32 = Color32::from_rgb(0x3d, 0xd6, 0x8c);
pub const ACCENT_DARK: Color32 = Color32::from_rgb(0x1f, 0x8a, 0x5a);

pub const WINDOW_WIDTH: f32 = 700.0;
pub const RESPONSE_HEIGHT: f32 = 500.0;
pub const RESPONSE_GAP: f32 = 4.0;
pub const MIN_SIZE: f32 = 250.0;
pub const COLLAPSED_SIZE: f32 = 48.0;
pub const DEFAULT_OPACITY: f32 = 0.95;
pub const FONT_INPUT: f32 = 14.0;
pub const FONT_BUTTON: f32 = 11.0;
pub const FONT_DISPLAY: f32 = 14.0;

pub fn apply(ctx: &egui::Context) {
    ctx.set_visuals(egui::Visuals::dark());
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(8.0, 4.0);
        let v = &mut s.visuals;
        v.widgets.noninteractive.fg_stroke.color = Color32::from_rgb(0xe6, 0xe6, 0xe6);
        v.widgets.inactive.fg_stroke.color = TEXT;
        v.widgets.hovered.fg_stroke.color = TEXT;
        v.widgets.active.fg_stroke.color = TEXT;
        v.panel_fill = BG;
        v.window_fill = Color32::from_rgb(0x14, 0x14, 0x14);
        v.extreme_bg_color = INPUT_BG;
        v.selection.bg_fill = ACCENT_DARK;
        v.hyperlink_color = LINK;
        v.widgets.inactive.weak_bg_fill = BUTTON;
        v.widgets.inactive.bg_fill = BUTTON;
        v.widgets.hovered.weak_bg_fill = BUTTON_HOVER;
        v.widgets.hovered.bg_fill = BUTTON_HOVER;
        v.widgets.active.weak_bg_fill = BUTTON_PRESSED;
        v.widgets.active.bg_fill = BUTTON_PRESSED;
        v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, INPUT_BORDER);
        v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, INPUT_FOCUS);
        v.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, ACCENT);
        v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, Color32::from_rgb(0x30, 0x30, 0x30));
        for w in [
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.noninteractive,
            &mut v.widgets.open,
        ] {
            w.corner_radius = egui::CornerRadius::same(6);
        }
        s.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(FONT_DISPLAY));
        s.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(13.0));
        s.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::monospace(13.0));
    });
}

/// A simple drawn parakeet mark (placeholder art, no logo copied).
pub fn draw_logo(painter: &egui::Painter, center: egui::Pos2, r: f32) {
    painter.circle_filled(center, r, ACCENT_DARK);
    painter.circle_filled(center + egui::vec2(-r * 0.12, -r * 0.1), r * 0.78, ACCENT);
    // head + beak + eye
    painter.circle_filled(center + egui::vec2(r * 0.18, -r * 0.28), r * 0.34, Color32::from_rgb(0xb8, 0xf5, 0x6a));
    let beak = vec![
        center + egui::vec2(r * 0.46, -r * 0.34),
        center + egui::vec2(r * 0.74, -r * 0.18),
        center + egui::vec2(r * 0.44, -r * 0.08),
    ];
    painter.add(egui::Shape::convex_polygon(beak, Color32::from_rgb(0xf2, 0x5c, 0x3c), egui::Stroke::NONE));
    painter.circle_filled(center + egui::vec2(r * 0.24, -r * 0.34), r * 0.07, Color32::BLACK);
    // tail
    let tail = vec![
        center + egui::vec2(-r * 0.3, r * 0.4),
        center + egui::vec2(-r * 0.62, r * 0.9),
        center + egui::vec2(-r * 0.05, r * 0.58),
    ];
    painter.add(egui::Shape::convex_polygon(tail, Color32::from_rgb(0x2b, 0x7c, 0xd6), egui::Stroke::NONE));
}
