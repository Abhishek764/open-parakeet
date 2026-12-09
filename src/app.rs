//! The two screens: the setup screen ("Enter Interview Details") and the
//! floating overlay used during the interview.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

use egui::{pos2, vec2, Color32, RichText};

use crate::audio::{Heard, Listener};
use crate::code_lang;
use crate::engine::{self, Chunk, Engine};
use crate::hotkeys::{Action, Hotkeys, Press, PREFIX, SPEC};
use crate::platform::{self, Hwnd, Shot};
use crate::resume;
use crate::sessions::{self, Entry, Session, MAX_HISTORY};
use crate::settings::Settings;
use crate::theme;

// ---- behaviour constants ----
const SUBMIT_COOLDOWN: Duration = Duration::from_millis(2000);
const OPACITY_STEP: f32 = 0.02;
const OPACITY_HOLD_INTERVAL: Duration = Duration::from_millis(60);
const PRESS_MIN: Duration = Duration::from_millis(130);
const OPACITY_HIDDEN: f32 = 0.0;
const OPACITY_VISIBLE: f32 = 0.9;
const SCROLL_PAGE: f32 = 0.8;
const SCROLL_HOLD: f32 = 0.07;
const SCROLL_HOLD_INTERVAL: Duration = Duration::from_millis(60);
const MOVE_STEP: f32 = 24.0;
const MOVE_HOLD_STEP: f32 = 8.0;
const MOVE_HOLD_INTERVAL: Duration = Duration::from_millis(16);
const MOVE_MIN_VISIBLE: f32 = 60.0;
const HOLD_SAFETY: Duration = Duration::from_secs(6); // stop a ramp if a key-up is never reported
const MAX_IMAGES: usize = 7;
const MIN_SELECTION: f32 = 50.0;
const SELECT_DIM: u8 = 120;
const SELECT_BORDER: Color32 = Color32::from_rgb(0, 120, 255);
const MAX_JD_CHARS: usize = 20_000;
const MAX_EXTRA_CHARS: usize = 20_000;
const MAX_JD_FILES: usize = 3;
const MAX_EXTRA_FILES: usize = 3;
const BAR_HEIGHT: f32 = 132.0;
const SETUP_SIZE: [f32; 2] = [640.0, 820.0];

#[derive(PartialEq)]
enum Screen {
    Setup,
    Overlay,
}

struct Pending {
    answer: engine::Answer,
    index: usize,
    /// Some(lang) when this run writes a code-language version of an answer.
    variant: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum ParseTarget {
    Resume,
    Job,
    Extra,
}

struct ParseJob {
    rx: Receiver<Result<String, String>>,
    target: ParseTarget,
    name: String,
}

struct Attachment {
    path: PathBuf,
    tex: egui::TextureHandle,
}

/// The frozen-screen area picker.
struct Selecting {
    shot: Shot,
    tex: egui::TextureHandle,
    start: Option<egui::Pos2>,
    end: Option<egui::Pos2>,
    note: String,
}

enum Capture {
    Idle,
    /// Overlay faded out for a few frames so it is not in the picture.
    Hiding { frames_left: u32, restore: f32 },
}

pub struct ScreenshotMode {
    pub path: PathBuf,
    pub frames: u32,
    pub requested: bool,
}

pub struct App {
    screen: Screen,
    settings: Settings,
    hwnd: Option<Hwnd>,
    claude_found: bool,
    codex_found: bool,

    // setup fields (memory only)
    resume_name: String,
    resume_text: String,
    resume_status: String,
    company: String,
    job: String,
    job_files: Vec<String>,
    extra: String,
    extra_files: Vec<String>,
    parse: Option<ParseJob>,
    show_shortcuts: bool,
    show_sessions: bool,
    past: Vec<Session>,
    open_past: Option<usize>,
    show_key: bool,
    note: String,

    // overlay
    /// Main box: speech-to-text of the call (editable).
    stt_text: String,
    /// Words of the phrase being spoken right now (StreamingPreviewPopup).
    interim: String,
    /// Typed box.
    manual: String,
    images: Vec<Attachment>,
    history: Vec<Entry>,
    view: usize,
    pending: Option<Pending>,
    last_submit: Option<Instant>,
    opacity: f32,
    collapsed: bool,
    expanded_size: egui::Vec2,
    status: String,
    status_color: Color32,
    started: Instant,
    started_unix: u64,
    hotkeys: Option<Hotkeys>,
    held: Vec<(Action, Instant, Instant)>, // action, pressed at, last step
    scroll_to: Option<f32>,
    scroll_offset: f32,
    scroll_view_h: f32,
    listener: Option<Listener>,
    listen_status: String,
    capture_hidden_ok: bool,
    capture: Capture,
    selecting: Option<Selecting>,
    capture_count: u32,
    /// OPEN_PARAKEET_DEMO=overlay opens straight into the overlay with a sample answer (for checks).
    demo_pending: bool,

    pub shot: Option<ScreenshotMode>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, shot: Option<ScreenshotMode>) -> Self {
        theme::apply(&cc.egui_ctx);
        let hwnd = window_handle(cc);
        let settings = Settings::load();
        let mut app = Self {
            screen: Screen::Setup,
            claude_found: engine::locate(Engine::Claude).is_some(),
            codex_found: engine::locate(Engine::Codex).is_some(),
            settings,
            hwnd,
            resume_name: String::new(),
            resume_text: String::new(),
            resume_status: "No file selected".into(),
            company: String::new(),
            job: String::new(),
            job_files: Vec::new(),
            extra: String::new(),
            extra_files: Vec::new(),
            parse: None,
            show_shortcuts: false,
            show_sessions: false,
            past: sessions::list(),
            open_past: None,
            show_key: false,
            note: String::new(),
            stt_text: String::new(),
            interim: String::new(),
            manual: String::new(),
            images: Vec::new(),
            history: Vec::new(),
            view: 0,
            pending: None,
            last_submit: None,
            opacity: theme::DEFAULT_OPACITY,
            collapsed: false,
            expanded_size: vec2(theme::WINDOW_WIDTH, BAR_HEIGHT + theme::RESPONSE_GAP + theme::RESPONSE_HEIGHT),
            status: String::new(),
            status_color: theme::MUTED,
            started: Instant::now(),
            started_unix: 0,
            hotkeys: None,
            held: Vec::new(),
            scroll_to: None,
            scroll_offset: 0.0,
            scroll_view_h: 0.0,
            listener: None,
            listen_status: String::new(),
            capture_hidden_ok: false,
            capture: Capture::Idle,
            selecting: None,
            capture_count: 0,
            demo_pending: std::env::var("OPEN_PARAKEET_DEMO").map(|v| v == "overlay").unwrap_or(false),
            shot,
        };
        // If only one engine is installed, pick it.
        if app.settings.engine == Engine::Claude && !app.claude_found && app.codex_found {
            app.settings.engine = Engine::Codex;
        } else if app.settings.engine == Engine::Codex && !app.codex_found && app.claude_found {
            app.settings.engine = Engine::Claude;
        }
        app
    }

    fn model(&self) -> &str {
        match self.settings.engine {
            Engine::Claude => &self.settings.claude_model,
            Engine::Codex => &self.settings.codex_model,
        }
    }
    fn model_mut(&mut self) -> &mut String {
        match self.settings.engine {
            Engine::Claude => &mut self.settings.claude_model,
            Engine::Codex => &mut self.settings.codex_model,
        }
    }
    fn engine_found(&self, e: Engine) -> bool {
        match e {
            Engine::Claude => self.claude_found,
            Engine::Codex => self.codex_found,
        }
    }
    fn say(&mut self, text: impl Into<String>, color: Color32) {
        self.status = text.into();
        self.status_color = color;
    }

    // ------------------------------------------------------------------ setup

    fn setup_ui(&mut self, ctx: &egui::Context) {
        self.poll_parse();
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(Color32::from_rgb(0x0d, 0x0f, 0x10)).inner_margin(egui::Margin::same(0)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    egui::Frame::new().inner_margin(egui::Margin::symmetric(28, 20)).show(ui, |ui| {
                        self.setup_header(ui);
                        ui.add_space(14.0);
                        self.card(ui, "AI that answers", |app, ui| app.engine_section(ui));
                        ui.add_space(10.0);
                        self.card(ui, "Enter Interview Details", |app, ui| app.details_section(ui));
                        ui.add_space(10.0);
                        self.card(ui, "Listening & privacy", |app, ui| app.listen_section(ui));
                        ui.add_space(14.0);
                        self.start_button(ui);
                        ui.add_space(10.0);
                        self.footer(ui);
                    });
                });
            });
        self.past_session_window(ctx);
    }

    fn setup_header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(56.0, 56.0), egui::Sense::hover());
            theme::draw_logo(ui.painter(), rect.center(), 26.0);
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.add_space(4.0);
                ui.label(RichText::new("Open Parakeet").size(26.0).strong().color(Color32::WHITE));
                ui.label(
                    RichText::new("Your floating interview copilot · runs on Claude Code or Codex")
                        .size(13.0)
                        .color(theme::MUTED),
                );
            });
        });
    }

    fn card(&mut self, ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut Self, &mut egui::Ui)) {
        egui::Frame::new()
            .fill(Color32::from_rgb(0x17, 0x19, 0x1b))
            .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(0x2a, 0x2e, 0x31)))
            .corner_radius(10.0)
            .inner_margin(egui::Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(title).size(16.0).strong().color(Color32::WHITE));
                ui.add_space(8.0);
                body(self, ui);
            });
    }

    fn engine_section(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for e in [Engine::Claude, Engine::Codex] {
                let found = self.engine_found(e);
                let selected = self.settings.engine == e;
                let text = format!("{}  {}", e.label(), if found { "✔" } else { "· not found" });
                let fill = if selected { theme::ACCENT_DARK } else { theme::BUTTON };
                let b = egui::Button::new(RichText::new(text).size(14.0).color(if found {
                    Color32::WHITE
                } else {
                    theme::MUTED
                }))
                .fill(fill)
                .min_size(vec2(200.0, 34.0));
                if ui.add(b).clicked() {
                    self.settings.engine = e;
                }
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Model:");
            let engine = self.settings.engine;
            let current = self.model().to_string();
            let shown = engine
                .models()
                .iter()
                .find(|(id, _)| *id == current)
                .map(|(_, n)| n.to_string())
                .unwrap_or_else(|| current.clone());
            egui::ComboBox::from_id_salt("setup_model")
                .selected_text(shown)
                .width(260.0)
                .show_ui(ui, |ui| {
                    for (id, name) in engine.models() {
                        ui.selectable_value(self.model_mut(), id.to_string(), *name);
                    }
                });
            ui.label(RichText::new("or type:").color(theme::MUTED));
            ui.add(egui::TextEdit::singleline(self.model_mut()).hint_text("model id").desired_width(120.0));
        });
        if !self.engine_found(self.settings.engine) {
            ui.add_space(4.0);
            let hint = match self.settings.engine {
                Engine::Claude => "Install Claude Code (npm i -g @anthropic-ai/claude-code) and run `claude` once to sign in.",
                Engine::Codex => "Install Codex (npm i -g @openai/codex) and run `codex login` once to sign in.",
            };
            ui.label(RichText::new(hint).color(theme::AMBER).size(12.5));
        } else {
            ui.label(
                RichText::new("Uses the account that CLI is already signed in with. No API keys, no middle-man server.")
                    .color(theme::MUTED)
                    .size(12.5),
            );
        }
    }

    fn pick_doc(title: &str) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .set_title(title)
            .add_filter("Document", &["pdf", "docx", "txt", "md"])
            .add_filter("All Files", &["*"])
            .pick_file()
    }

    fn details_section(&mut self, ui: &mut egui::Ui) {
        let idle = self.parse.is_none();
        ui.label("Resume (PDF or DOCX, Optional):");
        ui.horizontal(|ui| {
            if ui.add_enabled(idle, egui::Button::new("Browse...")).clicked() {
                if let Some(p) = Self::pick_doc("Select Resume") {
                    self.resume_name = file_name(&p);
                    self.resume_status = format!("Reading {}...", self.resume_name);
                    self.start_parse(p, ParseTarget::Resume);
                }
            }
            let color = if self.resume_text.is_empty() { theme::MUTED } else { theme::GREEN };
            ui.label(RichText::new(&self.resume_status).color(color));
            if !self.resume_text.is_empty() && ui.small_button("Remove").on_hover_text("Remove resume").clicked() {
                self.resume_text.clear();
                self.resume_name.clear();
                self.resume_status = "No file selected".into();
            }
        });
        ui.add_space(6.0);
        ui.label("Company Name (Optional):");
        ui.add(
            egui::TextEdit::singleline(&mut self.company)
                .hint_text("Enter company name...")
                .desired_width(f32::INFINITY),
        );
        ui.add_space(6.0);
        self.long_field(ui, ParseTarget::Job);
        ui.add_space(6.0);
        self.long_field(ui, ParseTarget::Extra);
        ui.add_space(4.0);
        ui.checkbox(&mut self.settings.answer_in_english, "Answer in English");
    }

    /// Job description / extra instructions: text plus up to 3 attached files,
    /// capped at 20,000 characters.
    fn long_field(&mut self, ui: &mut egui::Ui, target: ParseTarget) {
        let idle = self.parse.is_none();
        let (label, hint, rows, max_chars, max_files) = match target {
            ParseTarget::Job => (
                "Job Description (Optional):",
                "Paste the job description, or attach it as a file...",
                4,
                MAX_JD_CHARS,
                MAX_JD_FILES,
            ),
            _ => (
                "Provide extra Information/Instruction to AI (Optional):",
                "Enter any additional information...",
                2,
                MAX_EXTRA_CHARS,
                MAX_EXTRA_FILES,
            ),
        };
        let files = match target {
            ParseTarget::Job => self.job_files.len(),
            _ => self.extra_files.len(),
        };
        ui.horizontal(|ui| {
            ui.label(label);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let can = idle && files < max_files;
                let b = ui
                    .add_enabled(can, egui::Button::new(format!("Attach file ({files}/{max_files})")).small())
                    .on_disabled_hover_text(format!("Up to {max_files} files"));
                if b.clicked() {
                    if let Some(p) = Self::pick_doc("Select File") {
                        self.note = format!("Reading {}...", file_name(&p));
                        self.start_parse(p, target);
                    }
                }
            });
        });
        let text = match target {
            ParseTarget::Job => &mut self.job,
            _ => &mut self.extra,
        };
        ui.add(
            egui::TextEdit::multiline(text)
                .hint_text(hint)
                .char_limit(max_chars)
                .desired_rows(rows)
                .desired_width(f32::INFINITY),
        );
        let names = match target {
            ParseTarget::Job => &self.job_files,
            _ => &self.extra_files,
        };
        if !names.is_empty() {
            ui.label(RichText::new(format!("Attached: {}", names.join(", "))).size(12.0).color(theme::GREEN));
        }
    }

    fn listen_section(&mut self, ui: &mut egui::Ui) {
        ui.label("Deepgram key for live listening (Optional):");
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.settings.deepgram_key)
                    .password(!self.show_key)
                    .hint_text("Paste your own key to hear the interviewer automatically")
                    .desired_width((ui.available_width() - 70.0).max(100.0)),
            );
            if ui.small_button(if self.show_key { "Hide" } else { "Show" }).clicked() {
                self.show_key = !self.show_key;
            }
        });
        ui.horizontal(|ui| {
            ui.radio_value(&mut self.settings.multilingual, true, "Multilingual transcription");
            ui.radio_value(&mut self.settings.multilingual, false, "English only");
        });
        ui.label(
            RichText::new("Without a key you can still type questions or capture the screen.")
                .color(theme::MUTED)
                .size(12.5),
        );
        ui.add_space(6.0);
        ui.checkbox(
            &mut self.settings.hide_from_capture,
            "Hide the overlay from screen sharing and recordings (Windows 10 2004+)",
        );
        ui.checkbox(
            &mut self.settings.hotkeys_enabled,
            format!("Global shortcuts ({PREFIX} + key, work while another app is focused)"),
        );
    }

    fn start_button(&mut self, ui: &mut egui::Ui) {
        let ready = self.engine_found(self.settings.engine) && self.parse.is_none();
        let b = egui::Button::new(RichText::new("Start Session").size(18.0).strong().color(Color32::WHITE))
            .fill(if ready { theme::ACCENT_DARK } else { theme::BUTTON })
            .min_size(vec2(ui.available_width(), 46.0))
            .corner_radius(8.0);
        if ui.add_enabled(ready, b).clicked() {
            self.start_session(ui.ctx());
        }
        if !self.note.is_empty() {
            ui.label(RichText::new(&self.note).color(theme::AMBER));
        }
    }

    fn footer(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button(format!("Shortcut Keys {}", if self.show_shortcuts { "▴" } else { "▾" })).clicked() {
                self.show_shortcuts = !self.show_shortcuts;
            }
            let n = self.past.len();
            if ui.add_enabled(n > 0, egui::Button::new(format!("View Previous Sessions ({n})"))).clicked() {
                self.show_sessions = !self.show_sessions;
            }
        });
        if self.show_shortcuts {
            ui.add_space(6.0);
            egui::Grid::new("shortcuts").num_columns(2).spacing([24.0, 4.0]).show(ui, |ui| {
                for (_, _, key, what) in SPEC {
                    ui.label(RichText::new(format!("{PREFIX} + {key}")).monospace().color(theme::ACCENT));
                    ui.label(*what);
                    ui.end_row();
                }
            });
        }
        if self.show_sessions {
            ui.add_space(6.0);
            for (i, s) in self.past.iter().enumerate().take(30) {
                let label = format!(
                    "{}  ·  {}  ·  {} answer(s){}",
                    sessions::format_time(s.started_unix),
                    s.engine,
                    s.entries.len(),
                    if s.company.is_empty() { String::new() } else { format!("  ·  {}", s.company) }
                );
                if ui.link(label).clicked() {
                    self.open_past = Some(i);
                }
            }
        }
    }

    fn past_session_window(&mut self, ctx: &egui::Context) {
        let Some(i) = self.open_past else { return };
        let Some(s) = self.past.get(i).cloned() else {
            self.open_past = None;
            return;
        };
        let mut open = true;
        egui::Window::new(format!("Session · {}", sessions::format_time(s.started_unix)))
            .open(&mut open)
            .default_size(vec2(560.0, 520.0))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for e in &s.entries {
                        ui.label(RichText::new(format!("Q: {}", e.question)).color(theme::ACCENT).strong());
                        crate::markdown::show(ui, e.shown(), 13.5);
                        ui.separator();
                    }
                });
            });
        if !open {
            self.open_past = None;
        }
    }

    fn start_parse(&mut self, path: PathBuf, target: ParseTarget) {
        let (tx, rx) = std::sync::mpsc::channel();
        let name = file_name(&path);
        std::thread::spawn(move || {
            let _ = tx.send(resume::extract_text(&path));
        });
        self.parse = Some(ParseJob { rx, target, name });
    }

    fn poll_parse(&mut self) {
        let Some(job) = &self.parse else { return };
        let res = match job.rx.try_recv() {
            Ok(r) => r,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                self.parse = None;
                return;
            }
        };
        let (target, name) = (job.target, job.name.clone());
        self.parse = None;
        match (res, target) {
            (Ok(text), ParseTarget::Resume) => {
                self.resume_status = format!("{} · {} characters read", self.resume_name, text.chars().count());
                self.resume_text = text;
            }
            (Err(e), ParseTarget::Resume) => {
                self.resume_text.clear();
                self.resume_status = e;
            }
            (Ok(text), t) => {
                let (field, files, max) = match t {
                    ParseTarget::Job => (&mut self.job, &mut self.job_files, MAX_JD_CHARS),
                    _ => (&mut self.extra, &mut self.extra_files, MAX_EXTRA_CHARS),
                };
                if !field.trim().is_empty() {
                    field.push_str("\n\n");
                }
                field.push_str(text.trim());
                if field.chars().count() > max {
                    *field = field.chars().take(max).collect();
                    self.note = format!("Text was cut to the {max}-character limit.");
                } else {
                    self.note.clear();
                }
                files.push(name);
            }
            (Err(e), _) => self.note = e,
        }
    }

    fn start_session(&mut self, ctx: &egui::Context) {
        if let Err(e) = self.settings.save() {
            self.note = e;
        }
        self.screen = Screen::Overlay;
        self.history.clear();
        self.view = 0;
        self.stt_text.clear();
        self.manual.clear();
        self.images.clear();
        self.opacity = theme::DEFAULT_OPACITY;
        self.collapsed = false;
        self.started = Instant::now();
        self.started_unix = sessions::now_unix();
        let ready = format!(
            "Ready · {}{} · type a question, or {PREFIX} + S to capture the screen",
            self.settings.engine.label(),
            if self.model().is_empty() { String::new() } else { format!(" ({})", self.model()) }
        );
        self.say(ready, theme::MUTED);
        ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(egui::WindowLevel::AlwaysOnTop));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(self.expanded_size));
        ctx.send_viewport_cmd(egui::ViewportCommand::Title("Open Parakeet".into()));
        if let Some(h) = self.hwnd {
            self.capture_hidden_ok = self.settings.hide_from_capture && platform::set_capture_hidden(h, true);
        }
        if self.settings.hotkeys_enabled {
            self.hotkeys = Hotkeys::start();
            if let Some(hk) = &self.hotkeys {
                if !hk.failed.is_empty() {
                    let msg = format!("Some shortcuts are taken by another app: {PREFIX} + {}", hk.failed.join(", "));
                    self.say(msg, theme::AMBER);
                }
            }
        }
    }

    fn end_session(&mut self, ctx: &egui::Context) {
        self.save_session();
        self.past = sessions::list();
        if let Some(p) = self.pending.take() {
            p.answer.cancel.cancel();
        }
        self.listener = None;
        self.hotkeys = None;
        self.held.clear();
        self.selecting = None;
        if let Some(h) = self.hwnd {
            platform::set_capture_hidden(h, false);
        }
        self.screen = Screen::Setup;
        ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(egui::WindowLevel::Normal));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(SETUP_SIZE[0], SETUP_SIZE[1])));
    }

    fn save_session(&self) {
        sessions::save(&Session {
            started_unix: self.started_unix,
            engine: self.settings.engine.label().into(),
            company: self.company.clone(),
            entries: self.history.iter().filter(|e| !e.answer.is_empty()).cloned().collect(),
        });
    }

    // ---------------------------------------------------------------- asking

    fn context_block(&self) -> String {
        resume::interview_context(&self.resume_text, &self.company, &self.job)
    }

    /// Every finished earlier answer (history is capped at MAX_CONVERSATION_HISTORY = 50)
    /// goes with each question, with no further limit.
    fn earlier_turns(&self) -> String {
        let mut s = String::new();
        for e in &self.history {
            if e.answer.trim().is_empty() {
                continue;
            }
            s.push_str(&format!("Q: {}\nA: {}\n\n", e.question, e.shown()));
        }
        s
    }

    fn cancel_pending(&mut self) {
        if let Some(p) = self.pending.take() {
            p.answer.cancel.cancel();
            if let Some(e) = self.history.get_mut(p.index) {
                match &p.variant {
                    Some(lang) => {
                        if e.lang_variants.get(lang).map(|v| v.is_empty()).unwrap_or(false) {
                            e.lang_variants.remove(lang);
                            e.selected_lang = None;
                        }
                    }
                    None => {
                        if e.answer.is_empty() {
                            e.answer = "_(stopped: a new question was asked)_".into();
                        }
                    }
                }
            }
        }
    }

    /// Ask: typed text if any, else the transcript box.
    fn ask(&mut self) {
        let use_manual = !self.manual.trim().is_empty();
        self.submit(use_manual);
    }

    fn submit(&mut self, use_manual: bool) {
        if let Some(t) = self.last_submit {
            let left = SUBMIT_COOLDOWN.saturating_sub(t.elapsed());
            if !left.is_zero() {
                let msg = format!("Please wait {:.1}s before submitting again.", left.as_secs_f32());
                self.say(msg, theme::AMBER);
                return;
            }
        }
        let text = if use_manual { self.manual.trim().to_string() } else { self.stt_text.trim().to_string() };
        if text.is_empty() && self.images.is_empty() {
            self.say("Please enter some text or attach an image before submitting.", theme::AMBER);
            return;
        }
        // a new question replaces the answer in progress
        self.cancel_pending();
        self.last_submit = Some(Instant::now());

        let images: Vec<PathBuf> = self.images.drain(..).map(|a| a.path).collect();
        let mut prompt = String::new();
        let ctxblock = self.context_block();
        if !ctxblock.is_empty() {
            prompt.push_str("Interview context:\n");
            prompt.push_str(&ctxblock);
        }
        let earlier = self.earlier_turns();
        if !earlier.is_empty() {
            prompt.push_str("Earlier in this interview:\n");
            prompt.push_str(&earlier);
        }
        let n_img = images.len();
        let plural = if n_img == 1 { "" } else { "s" };
        let question_label = if images.is_empty() {
            prompt.push_str("Interviewer's question:\n");
            prompt.push_str(&text);
            text.clone()
        } else if text.is_empty() {
            prompt.push_str(engine::SCREEN_PROMPT);
            format!("Screen Capture [{n_img} image{plural}]")
        } else {
            prompt.push_str(&text);
            format!("{text}  [{n_img} image{plural}]")
        };
        let from_screen = !images.is_empty();
        self.history.push(Entry { question: question_label, from_screen, ..Default::default() });
        if self.history.len() > MAX_HISTORY {
            self.history.remove(0);
        }
        self.view = self.history.len() - 1;
        self.scroll_to = Some(0.0);
        let answer = engine::ask(engine::Request {
            engine: self.settings.engine,
            model: self.model().to_string(),
            system: engine::system_prompt(self.settings.answer_in_english, &self.extra),
            prompt,
            images,
        });
        self.pending = Some(Pending { answer, index: self.view, variant: None });
        if use_manual {
            self.manual.clear();
        } else {
            self.stt_text.clear();
            self.interim.clear();
        }
        let msg = if from_screen {
            "Please wait while AI analyzes the image(s).".to_string()
        } else {
            format!("Please wait while {} processes your request.", self.settings.engine.label())
        };
        self.say(msg, theme::LINK);
    }

    /// Code-language switcher button.
    fn switch_language(&mut self, index: usize, lang: &str) {
        let Some(e) = self.history.get(index) else { return };
        let base = code_lang::base_lang(&e.answer);
        if Some(lang) == base {
            self.history[index].selected_lang = None;
            return;
        }
        if e.lang_variants.get(lang).map(|v| !v.is_empty()).unwrap_or(false) {
            self.history[index].selected_lang = Some(lang.to_string());
            return;
        }
        let question = e.question.clone();
        let base_answer = e.answer.clone();
        self.cancel_pending();
        let mut prompt = String::new();
        let ctxblock = self.context_block();
        if !ctxblock.is_empty() {
            prompt.push_str("Interview context:\n");
            prompt.push_str(&ctxblock);
        }
        prompt.push_str(&format!("The question was: {question}\n\n"));
        prompt.push_str(&code_lang::translation_prompt(&base_answer, lang));
        let entry = &mut self.history[index];
        entry.lang_variants.insert(lang.to_string(), String::new());
        entry.selected_lang = Some(lang.to_string());
        let answer = engine::ask(engine::Request {
            engine: self.settings.engine,
            model: self.model().to_string(),
            system: engine::system_prompt(self.settings.answer_in_english, &self.extra),
            prompt,
            images: Vec::new(),
        });
        self.pending = Some(Pending { answer, index, variant: Some(lang.to_string()) });
        let msg = format!("Rewriting the code in {}...", code_lang::display_name(lang));
        self.say(msg, theme::LINK);
    }

    fn poll_answer(&mut self) {
        let Some(p) = &self.pending else { return };
        let (index, variant) = (p.index, p.variant.clone());
        let mut msgs = Vec::new();
        let mut finished = false;
        loop {
            match p.answer.rx.try_recv() {
                Ok(Chunk::Done) | Err(TryRecvError::Disconnected) => {
                    finished = true;
                    break;
                }
                Ok(m) => msgs.push(m),
                Err(TryRecvError::Empty) => break,
            }
        }
        let mut failed = false;
        if let Some(e) = self.history.get_mut(index) {
            let target = match &variant {
                Some(l) => e.lang_variants.entry(l.clone()).or_default(),
                None => &mut e.answer,
            };
            for m in msgs {
                match m {
                    Chunk::Text(t) => target.push_str(&t),
                    Chunk::Reset => target.clear(),
                    Chunk::Error(err) => {
                        if !target.is_empty() {
                            target.push_str("\n\n");
                        }
                        target.push_str(&format!("**Error:** {err}"));
                        failed = true;
                    }
                    Chunk::Done => {}
                }
            }
        }
        if failed {
            self.say("The AI ran into a problem (see answer).", theme::RED);
        }
        if finished {
            self.pending = None;
            if self.status_color != theme::RED {
                self.say("Answer ready", theme::GREEN);
            }
        }
    }

    // ------------------------------------------------------------- listening

    fn poll_listener(&mut self) {
        let Some(l) = &self.listener else { return };
        let mut stop = false;
        let mut msgs = Vec::new();
        loop {
            match l.rx.try_recv() {
                Ok(m) => msgs.push(m),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    stop = true;
                    break;
                }
            }
        }
        for m in msgs {
            match m {
                Heard::Status(s) => self.listen_status = s,
                Heard::Interim(t) => self.interim = t,
                Heard::Final(t) => {
                    if !self.stt_text.is_empty() && !self.stt_text.ends_with(' ') {
                        self.stt_text.push(' ');
                    }
                    self.stt_text.push_str(&t);
                    self.interim.clear();
                }
                Heard::Error(e) => {
                    self.say(e, theme::RED);
                    stop = true;
                }
            }
        }
        if stop {
            self.listener = None;
            self.interim.clear();
            self.listen_status.clear();
        }
    }

    fn toggle_listen(&mut self) {
        if self.listener.is_some() {
            self.listener = None;
            self.interim.clear();
            self.listen_status.clear();
            return;
        }
        let key = self.settings.deepgram_key.trim().to_string();
        if key.is_empty() {
            self.say("Add your Deepgram key on the setup screen to listen to the call.", theme::AMBER);
            return;
        }
        self.listener = Some(Listener::start(key, self.settings.multilingual));
        self.listen_status = "Starting...".into();
    }

    // --------------------------------------------------------- screen capture

    /// Analyze screen: take the
    /// whole screen, then let the user drag the area to keep.
    fn begin_capture(&mut self) {
        if self.selecting.is_some() || !matches!(self.capture, Capture::Idle) {
            return;
        }
        if self.images.len() >= MAX_IMAGES {
            self.say(format!("Maximum {MAX_IMAGES} images allowed. Remove some to add more."), theme::AMBER);
            return;
        }
        // Hide the window first. When capture hiding works the
        // overlay is already invisible to the grab; otherwise fade it out briefly.
        let frames = if self.capture_hidden_ok { 0 } else { 3 };
        self.capture = Capture::Hiding { frames_left: frames, restore: self.opacity };
        if frames > 0 {
            self.opacity = 0.0;
        }
    }

    fn tick_capture(&mut self, ctx: &egui::Context) {
        let Capture::Hiding { frames_left, restore } = self.capture else { return };
        if frames_left > 0 {
            self.capture = Capture::Hiding { frames_left: frames_left - 1, restore };
            ctx.request_repaint_after(Duration::from_millis(40));
            return;
        }
        self.capture = Capture::Idle;
        let shot = platform::capture_screen();
        self.opacity = restore;
        match shot {
            Ok(shot) => {
                let img = egui::ColorImage::from_rgba_unmultiplied([shot.w as usize, shot.h as usize], &shot.rgba);
                let tex = ctx.load_texture("screen-capture", img, egui::TextureOptions::LINEAR);
                self.selecting = Some(Selecting { shot, tex, start: None, end: None, note: String::new() });
            }
            Err(e) => self.say(e, theme::RED),
        }
    }

    fn selection_viewport(&mut self, ctx: &egui::Context) {
        let Some(sel) = self.selecting.as_mut() else { return };
        let mut done: Option<Option<Shot>> = None; // Some(Some)=picked, Some(None)=cancelled
        ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("open-parakeet-select"),
            egui::ViewportBuilder::default()
                .with_title("Select area")
                .with_decorations(false)
                .with_position(pos2(0.0, 0.0))
                .with_fullscreen(true)
                .with_always_on_top()
                .with_taskbar(false),
            |ctx, _class| {
                if ctx.input(|i| i.viewport().close_requested() || i.key_pressed(egui::Key::Escape)) {
                    done = Some(None);
                }
                egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| {
                    let rect = ui.max_rect();
                    let r = ui.interact(rect, egui::Id::new("select-area"), egui::Sense::drag());
                    let painter = ui.painter();
                    painter.image(
                        sel.tex.id(),
                        rect,
                        egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                    let dim = Color32::from_black_alpha(SELECT_DIM);
                    if r.drag_started() {
                        sel.start = r.interact_pointer_pos();
                        sel.end = sel.start;
                        sel.note.clear();
                    }
                    if r.dragged() {
                        if let Some(p) = r.interact_pointer_pos() {
                            sel.end = Some(p);
                        }
                    }
                    let chosen = match (sel.start, sel.end) {
                        (Some(a), Some(b)) => Some(egui::Rect::from_two_pos(a, b).intersect(rect)),
                        _ => None,
                    };
                    let scale = sel.shot.w as f32 / rect.width().max(1.0);
                    match chosen {
                        Some(s) if s.width() > 0.0 && s.height() > 0.0 => {
                            // dim everything except the selection
                            painter.rect_filled(egui::Rect::from_min_max(rect.min, pos2(rect.max.x, s.min.y)), 0.0, dim);
                            painter.rect_filled(egui::Rect::from_min_max(pos2(rect.min.x, s.max.y), rect.max), 0.0, dim);
                            painter.rect_filled(
                                egui::Rect::from_min_max(pos2(rect.min.x, s.min.y), pos2(s.min.x, s.max.y)),
                                0.0,
                                dim,
                            );
                            painter.rect_filled(
                                egui::Rect::from_min_max(pos2(s.max.x, s.min.y), pos2(rect.max.x, s.max.y)),
                                0.0,
                                dim,
                            );
                            painter.rect_stroke(
                                s,
                                0.0,
                                egui::Stroke::new(2.0_f32, SELECT_BORDER),
                                egui::StrokeKind::Outside,
                            );
                            let label = format!("{:.0} x {:.0}", s.width() * scale, s.height() * scale);
                            let at = pos2(s.min.x, (s.min.y - 22.0).max(rect.min.y + 2.0));
                            let galley =
                                painter.layout_no_wrap(label, egui::FontId::proportional(13.0), Color32::WHITE);
                            painter.rect_filled(
                                egui::Rect::from_min_size(at, galley.size() + vec2(10.0, 4.0)),
                                4.0,
                                SELECT_BORDER,
                            );
                            painter.galley(at + vec2(5.0, 2.0), galley, Color32::WHITE);
                        }
                        _ => {
                            painter.rect_filled(rect, 0.0, dim);
                        }
                    }
                    let hint = if sel.note.is_empty() {
                        "Click and drag to select area. Press Escape to cancel.".to_string()
                    } else {
                        sel.note.clone()
                    };
                    let galley = painter.layout_no_wrap(hint, egui::FontId::proportional(16.0), Color32::WHITE);
                    let at = pos2(rect.center().x - galley.size().x / 2.0, rect.min.y + 30.0);
                    painter.rect_filled(
                        egui::Rect::from_min_size(at - vec2(12.0, 8.0), galley.size() + vec2(24.0, 16.0)),
                        8.0,
                        Color32::from_black_alpha(200),
                    );
                    painter.galley(at, galley, Color32::WHITE);

                    if r.drag_stopped() {
                        if let Some(s) = chosen {
                            if s.width() >= MIN_SELECTION && s.height() >= MIN_SELECTION {
                                let x = ((s.min.x - rect.min.x) * scale).max(0.0) as u32;
                                let y = ((s.min.y - rect.min.y) * scale).max(0.0) as u32;
                                let crop =
                                    sel.shot.crop(x, y, (s.width() * scale) as u32, (s.height() * scale) as u32);
                                done = Some(Some(crop));
                            } else {
                                sel.note = format!(
                                    "Selection too small ({:.0} x {:.0}). Drag at least {MIN_SELECTION:.0} x {MIN_SELECTION:.0}.",
                                    s.width(),
                                    s.height()
                                );
                                sel.start = None;
                                sel.end = None;
                            }
                        }
                    }
                });
            },
        );
        match done {
            Some(Some(crop)) => {
                self.selecting = None;
                self.capture_count += 1;
                let path = crate::settings::dir()
                    .join("work")
                    .join(format!("capture-{}-{}.png", sessions::now_unix(), self.capture_count));
                match crop.save(&path) {
                    Ok(p) => {
                        let img =
                            egui::ColorImage::from_rgba_unmultiplied([crop.w as usize, crop.h as usize], &crop.rgba);
                        let tex =
                            ctx.load_texture(format!("thumb-{}", self.capture_count), img, egui::TextureOptions::LINEAR);
                        self.images.push(Attachment { path: p, tex });
                        let n = self.images.len();
                        let msg = format!(
                            "Image captured! ({n} image{} attached) · press Ask, or type a note first",
                            if n == 1 { "" } else { "s" }
                        );
                        self.say(msg, theme::GREEN);
                    }
                    Err(e) => self.say(e, theme::RED),
                }
            }
            Some(None) => {
                self.selecting = None;
                self.say("Screen capture cancelled", theme::MUTED);
            }
            None => {}
        }
    }

    // ------------------------------------------------------- window controls

    fn set_opacity(&mut self, v: f32) {
        self.opacity = v.clamp(0.0, 1.0); // MIN_WINDOW_OPACITY .. MAX_WINDOW_OPACITY
    }

    fn move_by(&mut self, ctx: &egui::Context, dx: f32, dy: f32) {
        let (outer, monitor) = ctx.input(|i| (i.viewport().outer_rect, i.viewport().monitor_size));
        let Some(r) = outer else { return };
        let mut x = r.min.x + dx;
        let mut y = r.min.y + dy;
        if let Some(m) = monitor {
            // keep at least MOVE_MIN_VISIBLE px of the overlay on screen
            x = x.clamp(MOVE_MIN_VISIBLE - r.width(), m.x - MOVE_MIN_VISIBLE);
            y = y.clamp(0.0, m.y - MOVE_MIN_VISIBLE);
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos2(x, y)));
    }

    fn toggle_collapse(&mut self, ctx: &egui::Context) {
        if self.collapsed {
            self.collapsed = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(self.expanded_size));
        } else {
            if let Some(s) = ctx.input(|i| i.viewport().inner_rect.map(|r| r.size())) {
                self.expanded_size = s;
            }
            self.collapsed = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(
                theme::COLLAPSED_SIZE,
                theme::COLLAPSED_SIZE,
            )));
        }
    }

    fn ensure_expanded(&mut self, ctx: &egui::Context) {
        if self.collapsed {
            self.toggle_collapse(ctx);
        }
    }

    fn show_entry(&mut self, delta: i32) {
        if self.history.is_empty() {
            return;
        }
        let max = self.history.len() as i32 - 1;
        self.view = (self.view as i32 + delta).clamp(0, max) as usize;
        self.scroll_to = Some(0.0);
    }

    fn scroll_by(&mut self, fraction: f32) {
        let step = self.scroll_view_h.max(100.0) * fraction;
        self.scroll_to = Some((self.scroll_offset + step).max(0.0));
    }

    /// Erase: the typed box if it has text, else the transcript box.
    fn erase(&mut self) {
        if !self.manual.trim().is_empty() {
            self.manual.clear();
        } else {
            self.stt_text.clear();
            self.interim.clear();
        }
    }

    /// One step of an action (a press, or one tick of a held key).
    fn step(&mut self, ctx: &egui::Context, a: Action, held: bool) {
        // Ask, screenshot, prev/next, scroll and move
        // first expand a collapsed overlay; collapse, erase and opacity do not.
        if !held
            && matches!(
                a,
                Action::Ask
                    | Action::Screenshot
                    | Action::HistoryPrev
                    | Action::HistoryNext
                    | Action::ScrollUp
                    | Action::ScrollDown
                    | Action::MoveUp
                    | Action::MoveDown
                    | Action::MoveLeft
                    | Action::MoveRight
            )
        {
            self.ensure_expanded(ctx);
        }
        match a {
            Action::ToggleCollapse if !held => self.toggle_collapse(ctx),
            Action::Ask if !held => {
                if self.last_submit.map(|t| t.elapsed() < SUBMIT_COOLDOWN).unwrap_or(false) {
                    return; // "[Hotkey] Ask ignored (submit cooldown)"
                }
                self.ask()
            }
            Action::Erase if !held => self.erase(),
            Action::Screenshot if !held => self.begin_capture(),
            Action::HistoryPrev if !held => self.show_entry(-1),
            Action::HistoryNext if !held => self.show_entry(1),
            Action::ScrollUp => self.scroll_by(-(if held { SCROLL_HOLD } else { SCROLL_PAGE })),
            Action::ScrollDown => self.scroll_by(if held { SCROLL_HOLD } else { SCROLL_PAGE }),
            Action::MoveUp | Action::MoveDown | Action::MoveLeft | Action::MoveRight => {
                let d = if held { MOVE_HOLD_STEP } else { MOVE_STEP };
                let (dx, dy) = match a {
                    Action::MoveUp => (0.0, -d),
                    Action::MoveDown => (0.0, d),
                    Action::MoveLeft => (-d, 0.0),
                    _ => (d, 0.0),
                };
                self.move_by(ctx, dx, dy);
            }
            Action::OpacityDown => self.set_opacity(self.opacity - OPACITY_STEP),
            Action::OpacityUp => self.set_opacity(self.opacity + OPACITY_STEP),
            Action::OpacityHidden if !held => self.set_opacity(OPACITY_HIDDEN),
            Action::OpacityVisible if !held => self.set_opacity(OPACITY_VISIBLE),
            _ => {}
        }
    }

    fn hold_interval(a: Action) -> Option<Duration> {
        match a {
            Action::OpacityDown | Action::OpacityUp => Some(OPACITY_HOLD_INTERVAL),
            Action::ScrollUp | Action::ScrollDown => Some(SCROLL_HOLD_INTERVAL),
            Action::MoveUp | Action::MoveDown | Action::MoveLeft | Action::MoveRight => Some(MOVE_HOLD_INTERVAL),
            _ => None,
        }
    }

    fn handle_hotkeys(&mut self, ctx: &egui::Context) {
        let presses = match &self.hotkeys {
            Some(h) => h.poll(),
            None => return,
        };
        // Ignore shortcuts while the area picker is open
        if self.selecting.is_some() {
            self.held.clear();
            return;
        }
        let now = Instant::now();
        for p in presses {
            match p {
                Press::Down(a) => {
                    if self.held.iter().any(|(h, _, _)| *h == a) {
                        continue;
                    }
                    self.step(ctx, a, false);
                    if Self::hold_interval(a).is_some() {
                        self.held.push((a, now, now));
                    }
                }
                Press::Up(a) => self.held.retain(|(h, _, _)| *h != a),
            }
        }
        let mut ticks = Vec::new();
        self.held.retain(|(_, start, _)| now.duration_since(*start) < HOLD_SAFETY);
        for (a, start, last) in self.held.iter_mut() {
            let every = Self::hold_interval(*a).unwrap_or(Duration::from_millis(60));
            if now.duration_since(*start) >= PRESS_MIN && now.duration_since(*last) >= every {
                *last = now;
                ticks.push(*a);
            }
        }
        for a in ticks {
            self.step(ctx, a, true);
        }
    }

    // --------------------------------------------------------------- overlay UI

    fn overlay_ui(&mut self, ctx: &egui::Context) {
        self.handle_hotkeys(ctx);
        self.poll_answer();
        self.poll_listener();
        self.tick_capture(ctx);
        self.selection_viewport(ctx);

        if self.collapsed {
            egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| {
                ui.set_opacity(self.opacity.max(0.0));
                let rect = ui.max_rect();
                let resp = ui.interact(rect, egui::Id::new("collapsed"), egui::Sense::click_and_drag());
                ui.painter().rect_filled(rect, 10.0, Color32::from_rgba_unmultiplied(0, 0, 0, 235));
                theme::draw_logo(ui.painter(), rect.center(), 18.0);
                if resp.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if resp.clicked() {
                    self.toggle_collapse(ctx);
                }
                resp.on_hover_text(format!("Expand ({PREFIX} + H)"));
            });
            return;
        }

        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| {
            ui.set_opacity(self.opacity);
            let full = ui.max_rect();
            let bar_rect = egui::Rect::from_min_size(full.min, vec2(full.width(), BAR_HEIGHT));
            let ans_rect = egui::Rect::from_min_max(pos2(full.min.x, bar_rect.max.y + theme::RESPONSE_GAP), full.max);
            ui.painter().rect_filled(bar_rect, 10.0, theme::BG);
            ui.painter().rect_stroke(
                bar_rect.shrink(0.5),
                10.0,
                egui::Stroke::new(1.0_f32, Color32::from_rgb(0x33, 0x33, 0x33)),
                egui::StrokeKind::Inside,
            );
            ui.painter().rect_filled(ans_rect, 10.0, theme::BG);

            let mut bar_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(bar_rect.shrink2(vec2(8.0, 6.0)))
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            bar_ui.set_clip_rect(bar_rect);
            self.bar(&mut bar_ui, ctx);

            let mut ans_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(ans_rect.shrink2(vec2(10.0, 8.0)))
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            self.answer_area(&mut ans_ui);

            // resize grip (bottom-right)
            let grip = egui::Rect::from_min_max(full.max - vec2(16.0, 16.0), full.max);
            let g = ui.interact(grip, egui::Id::new("grip"), egui::Sense::drag());
            for k in 0..3 {
                let o = 4.0 + k as f32 * 4.0;
                ui.painter().line_segment(
                    [pos2(grip.max.x - o, grip.max.y - 2.0), pos2(grip.max.x - 2.0, grip.max.y - o)],
                    egui::Stroke::new(1.0_f32, theme::INPUT_BORDER),
                );
            }
            if g.drag_started() {
                ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(egui::ResizeDirection::SouthEast));
            }
        });
    }

    fn icon_button(ui: &mut egui::Ui, icon: &str, tip: String, active: bool) -> egui::Response {
        let b = egui::Button::new(RichText::new(icon).size(15.0))
            .fill(if active { theme::ACCENT_DARK } else { theme::BUTTON })
            .min_size(vec2(30.0, 26.0));
        ui.add(b).on_hover_text(tip)
    }

    fn bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let key = |k: &str| format!("{PREFIX} + {k}");
        // row 1: controls
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let (r, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::click_and_drag());
            theme::draw_logo(ui.painter(), r.center(), 11.0);
            if resp.drag_started() {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            resp.on_hover_text("Drag to move (or Shift + Alt + I / J / K / L)");

            let listening = self.listener.is_some();
            if Self::icon_button(ui, "🎤", "Listen to system audio (needs your Deepgram key)".into(), listening).clicked() {
                self.toggle_listen();
            }
            let cap_tip = format!("Capture & analyze screen ({}) · {}/{MAX_IMAGES} attached", key("S"), self.images.len());
            if Self::icon_button(ui, "🖵", cap_tip, self.selecting.is_some()).clicked() {
                self.begin_capture();
            }
            if Self::icon_button(ui, "🗑", format!("Erase input box ({})", key("D")), false).clicked() {
                self.erase();
            }
            ui.separator();
            let n = self.history.len();
            if ui
                .add_enabled(self.view > 0, egui::Button::new("◀").min_size(vec2(24.0, 26.0)))
                .on_hover_text(format!("Previous answer ({})", key("[")))
                .clicked()
            {
                self.show_entry(-1);
            }
            ui.label(
                RichText::new(if n == 0 { "0/0".into() } else { format!("{}/{}", self.view + 1, n) })
                    .size(theme::FONT_BUTTON + 1.0)
                    .color(theme::MUTED),
            );
            if ui
                .add_enabled(n > 0 && self.view + 1 < n, egui::Button::new("▶").min_size(vec2(24.0, 26.0)))
                .on_hover_text(format!("Next answer ({})", key("]")))
                .clicked()
            {
                self.show_entry(1);
            }
            ui.separator();
            if ui
                .add(egui::Button::new("−").min_size(vec2(26.0, 26.0)))
                .on_hover_text(format!("More transparent ({})", key("-")))
                .clicked()
            {
                self.set_opacity(self.opacity - OPACITY_STEP);
            }
            ui.label(
                RichText::new(format!("{:.0}%", self.opacity * 100.0))
                    .size(theme::FONT_BUTTON + 1.0)
                    .color(theme::MUTED),
            );
            if ui
                .add(egui::Button::new("+").min_size(vec2(26.0, 26.0)))
                .on_hover_text(format!("More opaque ({})", key("=")))
                .clicked()
            {
                self.set_opacity(self.opacity + OPACITY_STEP);
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let exit = egui::Button::new(RichText::new("X").size(13.0).strong())
                    .fill(Color32::from_rgb(0x5a, 0x1e, 0x1e))
                    .min_size(vec2(28.0, 26.0));
                if ui.add(exit).on_hover_text("End session").clicked() {
                    self.end_session(ctx);
                }
                if Self::icon_button(ui, "_", format!("Collapse ({})", key("H")), false).clicked() {
                    self.toggle_collapse(ctx);
                }
                let secs = self.started.elapsed().as_secs();
                ui.label(RichText::new(format!("⏱ {:02}:{:02}", secs / 60, secs % 60)).size(12.0).color(theme::MUTED))
                    .on_hover_text("Session time");
                let engine = self.settings.engine;
                let current = self.model().to_string();
                let shown = engine
                    .models()
                    .iter()
                    .find(|(id, _)| *id == current)
                    .map(|(_, n)| n.split(" ·").next().unwrap_or(n).to_string())
                    .unwrap_or_else(|| current.clone());
                egui::ComboBox::from_id_salt("overlay_model")
                    .selected_text(RichText::new(shown).size(12.0))
                    .width(96.0)
                    .show_ui(ui, |ui| {
                        for (id, name) in engine.models() {
                            ui.selectable_value(self.model_mut(), id.to_string(), *name);
                        }
                    })
                    .response
                    .on_hover_text(format!("Model used by {}", engine.label()));
            });
        });

        ui.add_space(2.0);
        let send_w = 64.0;
        // row 2: transcript box (main input)
        ui.horizontal(|ui| {
            let r = ui.add(
                egui::TextEdit::singleline(&mut self.stt_text)
                    .hint_text("Speech to Text of System Audio...")
                    .font(egui::FontId::proportional(theme::FONT_INPUT))
                    .desired_width((ui.available_width() - send_w - 20.0).max(120.0))
                    .margin(egui::Margin::symmetric(8, 4)),
            );
            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.submit(false);
            }
            let busy = self.pending.is_some();
            let send = egui::Button::new(RichText::new(if busy { "Ask ↻" } else { "Ask" }).strong())
                .fill(theme::ACCENT_DARK)
                .min_size(vec2(send_w, 26.0));
            if ui
                .add(send)
                .on_hover_text(format!("Ask AI ({}) · typed text first, else the transcript", key("A")))
                .clicked()
            {
                self.ask();
            }
        });
        // row 3: typed box + live words
        ui.horizontal(|ui| {
            let r = ui.add(
                egui::TextEdit::singleline(&mut self.manual)
                    .hint_text("Ask any question manually ...")
                    .font(egui::FontId::proportional(theme::FONT_INPUT))
                    .desired_width((ui.available_width() - send_w - 20.0).max(120.0))
                    .margin(egui::Margin::symmetric(8, 4)),
            );
            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.submit(true);
            }
            let (txt, col) = if self.listener.is_some() {
                let t = if !self.interim.is_empty() { self.interim.clone() } else { self.listen_status.clone() };
                (t, theme::GREEN)
            } else {
                ("mic off".to_string(), theme::MUTED)
            };
            ui.add(egui::Label::new(RichText::new(txt).size(11.0).italics().color(col)).truncate());
        });
        // row 4: attachments + status
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let mut remove = None;
            for (i, a) in self.images.iter().enumerate() {
                let size = a.tex.size_vec2();
                let h = 18.0;
                let w = (size.x / size.y.max(1.0) * h).clamp(12.0, 40.0);
                ui.add(egui::Image::new((a.tex.id(), vec2(w, h))).corner_radius(3.0))
                    .on_hover_text(file_name(&a.path));
                if ui.small_button("x").on_hover_text("Remove this capture").clicked() {
                    remove = Some(i);
                }
            }
            if let Some(i) = remove {
                self.images.remove(i);
            }
            let status_w = (ui.available_width() - 170.0).max(60.0);
            ui.allocate_ui(vec2(status_w, 18.0), |ui| {
                ui.add(egui::Label::new(RichText::new(&self.status).size(12.0).color(self.status_color)).truncate());
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(6.0);
                if self.settings.hide_from_capture {
                    let (t, c) = if self.capture_hidden_ok {
                        ("• hidden from screen share", theme::GREEN)
                    } else {
                        ("• visible to screen share", theme::AMBER)
                    };
                    ui.label(RichText::new(t).size(11.0).color(c));
                }
            });
        });
    }

    fn answer_area(&mut self, ui: &mut egui::Ui) {
        if self.history.is_empty() {
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Answers appear here").size(18.0).color(Color32::from_rgb(0xbb, 0xbb, 0xbb)));
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "Type a question and press Enter · {PREFIX} + S to capture part of the screen · {PREFIX} + H to collapse"
                    ))
                    .size(12.5)
                    .color(theme::MUTED),
                );
            });
            return;
        }
        let index = self.view;
        let entry = self.history[index].clone();
        let streaming = self.pending.as_ref().map(|p| p.index == index).unwrap_or(false);
        let base_streaming = streaming && self.pending.as_ref().map(|p| p.variant.is_none()).unwrap_or(false);
        egui::Frame::new()
            .fill(theme::DISPLAY_BG)
            .corner_radius(6.0)
            .inner_margin(egui::Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(format!("Q: {}", entry.question)).color(theme::ACCENT).size(13.5));
            });
        // code-language switcher
        if !base_streaming && code_lang::has_switchable_code(&entry.answer) {
            let base = code_lang::base_lang(&entry.answer);
            let current = entry.selected_lang.clone().or(base.map(|s| s.to_string()));
            let mut clicked = None;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(RichText::new("Code in:").size(12.0).color(theme::MUTED));
                for (id, label) in code_lang::LANGUAGES {
                    let on = current.as_deref() == Some(*id);
                    let b = egui::Button::new(RichText::new(*label).size(12.0))
                        .fill(if on { theme::ACCENT_DARK } else { theme::BUTTON })
                        .min_size(vec2(36.0, 20.0));
                    let tip = format!("Show this answer with {} code", code_lang::display_name(id));
                    if ui.add(b).on_hover_text(tip).clicked() {
                        clicked = Some(*id);
                    }
                }
            });
            if let Some(l) = clicked {
                self.switch_language(index, l);
            }
        } else {
            ui.add_space(4.0);
        }
        let shown = self.history[index].shown().to_string();
        let mut area = egui::ScrollArea::vertical().id_salt("answer").auto_shrink([false, false]);
        if let Some(y) = self.scroll_to.take() {
            area = area.vertical_scroll_offset(y);
        }
        let out = area.show(ui, |ui| {
            if shown.is_empty() && streaming {
                ui.label(RichText::new("Thinking...").color(theme::MUTED).italics());
            } else {
                crate::markdown::show(ui, &shown, theme::FONT_DISPLAY);
                if streaming {
                    ui.label(RichText::new("▍").color(theme::ACCENT));
                }
            }
            ui.add_space(12.0);
        });
        self.scroll_offset = out.state.offset.y;
        self.scroll_view_h = out.inner_rect.height();
    }

    fn start_demo(&mut self, ctx: &egui::Context) {
        self.start_session(ctx);
        self.history.push(Entry {
            question: "Tell me about a time you improved the performance of a system.".into(),
            answer: "In my last role I cut our API's p95 latency from **820 ms to 190 ms** by profiling the hot path and caching what didn't need to be recomputed.\n\n- **Situation:** checkout calls were timing out at peak traffic\n- **Action:** added tracing, found N+1 queries, batched them and added a Redis cache\n- **Result:** 4x faster responses and 30% lower database load\n\n```python\ndef get_prices(ids):\n    cached = cache.get_many(ids)\n    missing = [i for i in ids if i not in cached]\n    return {**cached, **db.fetch_prices(missing)}\n```\n\nTime: O(n) · Space: O(n)".into(),
            ..Default::default()
        });
        self.view = 0;
        self.stt_text = "So how would you make that lookup faster if the cache is cold?".into();
        self.say("Answer ready", theme::GREEN);
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.demo_pending {
            self.demo_pending = false;
            self.start_demo(ctx);
        }
        match self.screen {
            Screen::Setup => self.setup_ui(ctx),
            Screen::Overlay => {
                self.overlay_ui(ctx);
                // keep polling hotkeys / streams while another app is focused
                let fast = self.pending.is_some() || !self.held.is_empty() || self.listener.is_some();
                ctx.request_repaint_after(if fast { Duration::from_millis(16) } else { Duration::from_millis(50) });
            }
        }
        if self.parse.is_some() {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
        crate::screenshot_tick(self, ctx);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(p) = self.pending.take() {
            p.answer.cancel.cancel();
        }
        if self.screen == Screen::Overlay {
            self.save_session();
        }
        let _ = self.settings.save();
    }
}

fn file_name(p: &std::path::Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
}

fn window_handle(cc: &eframe::CreationContext<'_>) -> Option<Hwnd> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let h = cc.window_handle().ok()?;
    match h.as_raw() {
        RawWindowHandle::Win32(w) => Some(Hwnd(w.hwnd.get())),
        _ => None,
    }
}

pub fn setup_size() -> [f32; 2] {
    SETUP_SIZE
}
