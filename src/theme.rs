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

/// The Open Parakeet mark (assets/brand/logo.svg), drawn from an embedded PNG.
/// `r` is half the size of the square it fills.
pub fn draw_logo(painter: &egui::Painter, center: egui::Pos2, r: f32) {
    let ctx = painter.ctx();
    let id = egui::Id::new("open-parakeet-logo");
    let tex = ctx.data_mut(|d| d.get_temp::<egui::TextureHandle>(id)).unwrap_or_else(|| {
        let tex = ctx.load_texture("logo", logo_image(), egui::TextureOptions {
            mipmap_mode: Some(egui::TextureFilter::Linear),
            ..egui::TextureOptions::LINEAR
        });
        ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
        tex
    });
    let rect = egui::Rect::from_center_size(center, egui::vec2(2.0 * r, 2.0 * r) * 1.15);
    let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    painter.image(tex.id(), rect, uv, Color32::WHITE);
}

fn logo_image() -> egui::ColorImage {
    match image::load_from_memory(include_bytes!("../assets/brand/logo-256.png")) {
        Ok(img) => {
            let img = img.to_rgba8();
            let size = [img.width() as usize, img.height() as usize];
            egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw())
        }
        Err(_) => egui::ColorImage::new([1, 1], Color32::TRANSPARENT),
    }
}

/// Window / taskbar icon (assets/brand/icon-256.png).
pub fn window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(include_bytes!("../assets/brand/icon-256.png")).ok()?.to_rgba8();
    Some(egui::IconData { width: img.width(), height: img.height(), rgba: img.into_raw() })
}
