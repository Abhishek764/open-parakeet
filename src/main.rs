//! Open Parakeet - an open-source floating AI interview copilot.
//!
//! Run normally to use it. `--screenshot <file.png>` draws ~120 frames
//! without taking focus, saves the window as a PNG and exits (used by checks).

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod audio;
mod code_lang;
mod engine;
mod hotkeys;
mod markdown;
mod platform;
mod resume;
mod sessions;
mod settings;
mod theme;

use std::path::PathBuf;

const SCREENSHOT_FRAMES: u32 = 120;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let has = |names: &[&str]| args.iter().any(|a| names.contains(&a.as_str()));

    if has(&["--help", "-h", "--version", "-V", "--ask"]) {
        let colour = platform::attach_console();
        if has(&["--version", "-V"]) {
            println!("{}", version_line());
            return Ok(());
        }
        if has(&["--help", "-h"]) {
            print_help(colour);
            return Ok(());
        }
    }

    // `--ask "question" [--engine codex] [--model m]`: answer in the terminal, no window.
    if let Some(q) = args.iter().position(|a| a == "--ask").and_then(|i| args.get(i + 1)) {
        return Ok(ask_in_terminal(&args, q));
    }

    let shot_path = args
        .iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from);

    let size = app::setup_size();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Open Parakeet")
        .with_inner_size(size)
        .with_min_inner_size([theme::COLLAPSED_SIZE, theme::COLLAPSED_SIZE])
        .with_transparent(true);
    if let Some(icon) = theme::window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let mut options = eframe::NativeOptions::default();
    if shot_path.is_some() {
        viewport = viewport.with_active(false);
        #[cfg(windows)]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
        #[cfg(target_os = "macos")]
        {
            options.event_loop_builder = Some(Box::new(|b| {
                use eframe::winit::platform::macos::EventLoopBuilderExtMacOS;
                b.with_activate_ignoring_other_apps(false);
            }));
        }
        options.run_and_return = true;
    }
    options.viewport = viewport;

    eframe::run_native(
        "Open Parakeet",
        options,
        Box::new(move |cc| {
            let shot = shot_path.map(|path| app::ScreenshotMode { path, frames: 0, requested: false });
            Ok(Box::new(app::App::new(cc, shot)))
        }),
    )
}

fn print_help(colour: bool) {
    let banner = if colour {
        include_str!("../assets/brand/ascii/banner-ansi.txt")
    } else {
        include_str!("../assets/brand/ascii/banner-ascii.txt")
    };
    println!("\n{banner}");
    println!(
        "Open Parakeet {} - floating AI interview copilot (Claude Code / Codex)
{}

Usage:
  open-parakeet                          start the app
  open-parakeet --ask \"question\"         answer in the terminal (Claude Code)
      [--engine codex] [--model <id>] [--image <file.png>]
  open-parakeet --screenshot <file.png>  draw ~120 frames, save the window, exit
  open-parakeet --version                print the version and architecture
  open-parakeet --help                   show this help
",
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_REPOSITORY"),
    );
}

/// The version and the build, e.g. `open-parakeet 0.1.0 (windows x64)`.
fn version_line() -> String {
    // The names used for the downloads.
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    };
    format!("open-parakeet {} ({} {arch})", env!("CARGO_PKG_VERSION"), std::env::consts::OS)
}

fn ask_in_terminal(args: &[String], question: &str) {
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let engine = match flag("--engine").as_deref() {
        Some("codex") => engine::Engine::Codex,
        _ => engine::Engine::Claude,
    };
    let answer = engine::ask(engine::Request {
        engine,
        model: flag("--model").unwrap_or_default(),
        system: engine::system_prompt(true, ""),
        prompt: format!("Interviewer's question:\n{question}"),
        images: flag("--image")
            .map(|p| {
                let full = std::fs::canonicalize(&p).unwrap_or_else(|_| PathBuf::from(&p));
                let s = full.to_string_lossy();
                PathBuf::from(s.strip_prefix(r"\\?\").unwrap_or(&s).to_string())
            })
            .into_iter()
            .collect(),
    });
    use std::io::Write;
    for chunk in answer.rx {
        match chunk {
            engine::Chunk::Text(t) => {
                print!("{t}");
                let _ = std::io::stdout().flush();
            }
            engine::Chunk::Reset => println!(),
            engine::Chunk::Error(e) => eprintln!("\nerror: {e}"),
            engine::Chunk::Done => break,
        }
    }
    println!();
}

/// Drives `--screenshot`: count frames, ask for a picture, save it, close.
pub fn screenshot_tick(app: &mut app::App, ctx: &egui::Context) {
    let Some(shot) = app.shot.as_mut() else { return };
    shot.frames += 1;
    if shot.frames >= SCREENSHOT_FRAMES && !shot.requested {
        shot.requested = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
    }
    let image = ctx.input(|i| {
        i.events.iter().find_map(|e| match e {
            egui::Event::Screenshot { image, .. } => Some(image.clone()),
            _ => None,
        })
    });
    if let Some(img) = image {
        let [w, h] = img.size;
        let mut rgba = Vec::with_capacity(w * h * 4);
        for p in &img.pixels {
            // the window clears to transparent; flatten onto the page colour
            let [r, g, b, a] = p.to_srgba_unmultiplied();
            let bg = [0x0d_u8, 0x0f, 0x10];
            let mix = |c: u8, k: u8| ((c as u16 * a as u16 + k as u16 * (255 - a as u16)) / 255) as u8;
            rgba.extend_from_slice(&[mix(r, bg[0]), mix(g, bg[1]), mix(b, bg[2]), 255]);
        }
        if let Some(dir) = shot.path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        match image::RgbaImage::from_raw(w as u32, h as u32, rgba) {
            Some(buf) => {
                if let Err(e) = buf.save(&shot.path) {
                    eprintln!("could not save screenshot: {e}");
                }
            }
            None => eprintln!("screenshot had an unexpected size"),
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    } else {
        ctx.request_repaint();
    }
}
