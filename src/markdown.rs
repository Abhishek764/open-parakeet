//! A small Markdown renderer for answers: headings, bullets, numbered lists,
//! **bold**, `inline code` and fenced code blocks.

use egui::text::LayoutJob;
use egui::{Color32, FontId, TextFormat};

use crate::theme;

pub fn show(ui: &mut egui::Ui, text: &str, size: f32) {
    let mut in_code = false;
    let mut code = String::new();
    let mut lang = String::new();
    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with("```") {
            if in_code {
                code_block(ui, &code, &lang);
                code.clear();
                in_code = false;
            } else {
                in_code = true;
                lang = t.trim_start_matches('`').trim().to_string();
            }
            continue;
        }
        if in_code {
            code.push_str(line);
            code.push('\n');
            continue;
        }
        if t.is_empty() {
            ui.add_space(size * 0.4);
            continue;
        }
        let hashes = t.chars().take_while(|c| *c == '#').count();
        if hashes > 0 && t[hashes..].starts_with(' ') {
            let grow = match hashes {
                1 => 1.35,
                2 => 1.2,
                _ => 1.08,
            };
            ui.add(egui::Label::new(inline(&t[hashes + 1..], size * grow, true)).wrap());
            continue;
        }
        let indent = (line.len() - t.len()) as f32 * 4.0;
        if let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")).or_else(|| t.strip_prefix("• ")) {
            bullet(ui, "•", rest, size, indent);
            continue;
        }
        let digits = t.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits > 0 && t[digits..].starts_with(". ") {
            bullet(ui, &t[..digits + 1], &t[digits + 2..], size, indent);
            continue;
        }
        ui.add(egui::Label::new(inline(t, size, false)).wrap());
    }
    if in_code && !code.is_empty() {
        code_block(ui, &code, &lang); // still streaming
    }
}

fn bullet(ui: &mut egui::Ui, mark: &str, rest: &str, size: f32, indent: f32) {
    ui.horizontal_top(|ui| {
        ui.add_space(4.0 + indent);
        ui.label(egui::RichText::new(mark).color(theme::ACCENT).size(size));
        ui.add(egui::Label::new(inline(rest, size, false)).wrap());
    });
}

fn code_block(ui: &mut egui::Ui, code: &str, lang: &str) {
    egui::Frame::new()
        .fill(theme::INPUT_BG)
        .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(0x3a, 0x3a, 0x3a)))
        .corner_radius(6.0)
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !lang.is_empty() {
                ui.label(egui::RichText::new(lang).small().color(theme::MUTED));
            }
            ui.add(
                egui::Label::new(
                    egui::RichText::new(code.trim_end_matches('\n'))
                        .monospace()
                        .color(Color32::from_rgb(0xdd, 0xdd, 0xdd)),
                )
                .wrap(),
            );
        });
}

/// **bold** and `code` inside one line.
fn inline(s: &str, size: f32, heading: bool) -> LayoutJob {
    let mut job = LayoutJob::default();
    let mut bold = heading;
    let mut code = false;
    let mut buf = String::new();
    let flush = |job: &mut LayoutJob, buf: &mut String, bold: bool, code: bool| {
        if buf.is_empty() {
            return;
        }
        let fmt = if code {
            TextFormat {
                font_id: FontId::monospace(size * 0.92),
                color: Color32::from_rgb(0xff, 0xc8, 0x7a),
                background: theme::INPUT_BG,
                ..Default::default()
            }
        } else {
            TextFormat {
                font_id: FontId::proportional(size),
                color: if bold { Color32::WHITE } else { Color32::from_rgb(0xe8, 0xe8, 0xe8) },
                ..Default::default()
            }
        };
        // egui has no bold face by default: brighten bold runs and underline headings lightly.
        let mut fmt = fmt;
        if bold && !code && !heading {
            fmt.color = theme::ACCENT;
        }
        job.append(buf, 0.0, fmt);
        buf.clear();
    };
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if !code && i + 1 < chars.len() && chars[i] == '*' && chars[i + 1] == '*' {
            flush(&mut job, &mut buf, bold, code);
            bold = !bold;
            i += 2;
            continue;
        }
        if chars[i] == '`' {
            flush(&mut job, &mut buf, bold, code);
            code = !code;
            i += 1;
            continue;
        }
        buf.push(chars[i]);
        i += 1;
    }
    flush(&mut job, &mut buf, bold, code);
    job.wrap.max_width = f32::INFINITY;
    job
}
