//! Talks to the AI through the command-line tools already on this computer:
//! Claude Code (`claude`) or OpenAI Codex (`codex`). No API keys and no
//! middle-man server: whatever account those tools are signed in with answers.
//!
//! Each question starts one CLI run. The prompt goes in through stdin (no
//! command-line length limit), and the answer streams back line by line as
//! JSON events, which are turned into text chunks for the overlay.

use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Engine {
    Claude,
    Codex,
}

impl Engine {
    pub fn label(self) -> &'static str {
        match self {
            Engine::Claude => "Claude Code",
            Engine::Codex => "Codex",
        }
    }
    fn program(self) -> &'static str {
        match self {
            Engine::Claude => "claude",
            Engine::Codex => "codex",
        }
    }
    /// Suggested models for the quick picker. "" = the CLI's default.
    pub fn models(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Engine::Claude => &[
                ("", "Default"),
                ("haiku", "Haiku · fastest"),
                ("sonnet", "Sonnet · balanced"),
                ("opus", "Opus · for hard questions"),
            ],
            Engine::Codex => &[
                ("", "Default"),
                ("gpt-5.4-mini", "GPT-5.4 mini · fastest"),
                ("gpt-5.6-sol", "GPT-5.6 Sol · complex questions"),
            ],
        }
    }
}

pub enum Chunk {
    Text(String),
    /// Throw away text so far (it was narration before a tool call, not the answer).
    Reset,
    Done,
    Error(String),
}

pub struct Request {
    pub engine: Engine,
    pub model: String,
    pub system: String,
    pub prompt: String,
    /// Screen captures to look at (up to 7 per question).
    pub images: Vec<PathBuf>,
}

/// Stops a running answer: the stream in progress is cancelled when a
/// new question is sent.
#[derive(Clone, Default)]
pub struct Cancel {
    pid: Arc<Mutex<Option<u32>>>,
    stopped: Arc<AtomicBool>,
}

impl Cancel {
    pub fn cancel(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        if let Ok(guard) = self.pid.lock() {
            if let Some(pid) = *guard {
                kill_tree(pid);
            }
        }
    }
    fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::SeqCst)
    }
}

fn kill_tree(pid: u32) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // /T: also the node process behind codex.cmd
        let _ = Command::new("taskkill")
            .args(["/T", "/F", "/PID", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(0x0800_0000)
            .status();
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("kill").args(["-9", &pid.to_string()]).status();
    }
}

pub struct Answer {
    pub rx: Receiver<Chunk>,
    pub cancel: Cancel,
}

/// Where the CLIs run: an empty private folder, so they never see or touch
/// the user's projects and no project hooks or settings apply.
fn work_dir() -> PathBuf {
    let d = crate::settings::dir().join("work");
    let _ = std::fs::create_dir_all(&d);
    d
}

/// Find the program on PATH. npm installs Codex as a `.cmd` shim on Windows,
/// which `Command` does not find by bare name.
pub fn locate(engine: Engine) -> Option<PathBuf> {
    let name = engine.program();
    let exts: &[&str] = if cfg!(windows) { &[".exe", ".cmd", ".bat", ""] } else { &[""] };
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        for ext in exts {
            let p = dir.join(format!("{name}{ext}"));
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

fn command_for(program: &PathBuf) -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let is_script = program
            .extension()
            .map(|e| e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat"))
            .unwrap_or(false);
        let mut c = if is_script {
            let mut c = Command::new("cmd");
            c.arg("/C").arg(program);
            c
        } else {
            Command::new(program)
        };
        c.creation_flags(CREATE_NO_WINDOW);
        c
    }
    #[cfg(not(windows))]
    {
        Command::new(program)
    }
}

/// Start answering; chunks arrive on the returned channel.
pub fn ask(req: Request) -> Answer {
    let (tx, rx) = channel();
    let cancel = Cancel::default();
    let c = cancel.clone();
    std::thread::spawn(move || {
        match run(&req, &tx, &c) {
            Err(e) if !c.is_stopped() => {
                let _ = tx.send(Chunk::Error(e));
            }
            _ => {}
        }
        let _ = tx.send(Chunk::Done);
    });
    Answer { rx, cancel }
}

fn run(req: &Request, tx: &Sender<Chunk>, cancel: &Cancel) -> Result<(), String> {
    let program = locate(req.engine).ok_or_else(|| {
        format!(
            "{} was not found. Install it and sign in once in a terminal ({}), then try again.",
            req.engine.label(),
            match req.engine {
                Engine::Claude => "npm i -g @anthropic-ai/claude-code, then run: claude",
                Engine::Codex => "npm i -g @openai/codex, then run: codex login",
            }
        )
    })?;
    let mut cmd = command_for(&program);
    let mut prompt = String::new();
    match req.engine {
        Engine::Claude => {
            cmd.args([
                "-p",
                "--output-format",
                "stream-json",
                "--verbose",
                "--include-partial-messages",
                "--setting-sources",
                "project",
                "--strict-mcp-config",
                "--disable-slash-commands",
            ]);
            if req.images.is_empty() {
                cmd.args(["--tools", ""]);
            } else {
                cmd.args(["--tools", "Read", "--allowedTools", "Read"]);
            }
            if !req.model.is_empty() {
                cmd.args(["--model", &req.model]);
            }
            cmd.args(["--append-system-prompt", &req.system]);
            prompt.push_str(&req.prompt);
            if !req.images.is_empty() {
                prompt.push_str("\n\nThe screen capture(s) are these image files:\n");
                for img in &req.images {
                    prompt.push_str(&format!("- {}\n", img.display()));
                }
                prompt.push_str("Open each with the Read tool, then answer.");
            }
        }
        Engine::Codex => {
            cmd.args([
                "exec",
                "--json",
                "--skip-git-repo-check",
                "--ephemeral",
                "-s",
                "read-only",
            ]);
            if !req.model.is_empty() {
                cmd.args(["-m", &req.model]);
            }
            for img in &req.images {
                cmd.arg("-i").arg(img);
            }
            cmd.args(["--", "-"]);
            prompt.push_str(&req.system);
            prompt.push_str("\n\n");
            prompt.push_str(&req.prompt);
        }
    }
    cmd.current_dir(work_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    if cancel.is_stopped() {
        return Ok(());
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Could not start {}: {e}", req.engine.label()))?;
    if let Ok(mut g) = cancel.pid.lock() {
        *g = Some(child.id());
    }
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(prompt.as_bytes())
            .map_err(|e| format!("Could not send the question: {e}"))?;
    }
    let stderr = child.stderr.take();
    let err_thread = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(mut e) = stderr {
            let _ = std::io::Read::read_to_string(&mut e, &mut s);
        }
        s
    });

    let stdout = child.stdout.take().ok_or("no output")?;
    let mut got_text = false;
    let mut error: Option<String> = None;
    for line in BufReader::new(stdout).lines() {
        let Ok(line) = line else { break };
        if cancel.is_stopped() {
            break;
        }
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) else { continue };
        match req.engine {
            Engine::Claude => parse_claude(&v, tx, &mut got_text, &mut error),
            Engine::Codex => parse_codex(&v, tx, &mut got_text, &mut error),
        }
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    let stderr_text = err_thread.join().unwrap_or_default();
    if cancel.is_stopped() {
        return Ok(());
    }
    if let Some(e) = error {
        return Err(e);
    }
    if !got_text {
        let tail: String = stderr_text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .last()
            .unwrap_or("")
            .chars()
            .take(400)
            .collect();
        return Err(if status.success() {
            "The AI finished without an answer.".into()
        } else if tail.is_empty() {
            format!("{} stopped ({status}). Is it signed in?", req.engine.label())
        } else {
            format!("{}: {tail}", req.engine.label())
        });
    }
    Ok(())
}

/// Claude Code stream-json: partial text arrives as `stream_event` deltas; the
/// full message and the final `result` repeat it, so they are only used when no
/// delta came through.
fn parse_claude(v: &serde_json::Value, tx: &Sender<Chunk>, got: &mut bool, err: &mut Option<String>) {
    match v["type"].as_str() {
        Some("stream_event") => {
            let ev = &v["event"];
            if ev["type"] == "content_block_start" && ev["content_block"]["type"] == "tool_use" {
                // keep `got` set: the full `assistant` message must not resend the narration
                if *got {
                    let _ = tx.send(Chunk::Reset);
                }
                return;
            }
            if ev["type"] == "content_block_delta" && ev["delta"]["type"] == "text_delta" {
                if let Some(t) = ev["delta"]["text"].as_str() {
                    *got = true;
                    let _ = tx.send(Chunk::Text(t.to_string()));
                }
            }
        }
        Some("assistant") if !*got => {
            if let Some(items) = v["message"]["content"].as_array() {
                for it in items {
                    if it["type"] == "text" {
                        if let Some(t) = it["text"].as_str() {
                            *got = true;
                            let _ = tx.send(Chunk::Text(t.to_string()));
                        }
                    }
                }
            }
        }
        Some("result") => {
            if v["is_error"].as_bool() == Some(true) {
                *err = Some(
                    v["result"]
                        .as_str()
                        .unwrap_or("Claude Code reported an error")
                        .to_string(),
                );
            } else if !*got {
                if let Some(t) = v["result"].as_str() {
                    *got = true;
                    let _ = tx.send(Chunk::Text(t.to_string()));
                }
            }
        }
        _ => {}
    }
}

/// Codex `exec --json`: the answer arrives as a completed `agent_message` item.
fn parse_codex(v: &serde_json::Value, tx: &Sender<Chunk>, got: &mut bool, err: &mut Option<String>) {
    let ty = v["type"].as_str().unwrap_or("");
    if ty == "item.completed" || ty == "item.updated" {
        let item = &v["item"];
        let kind = item["type"].as_str().or(item["item_type"].as_str()).unwrap_or("");
        if kind == "agent_message" && ty == "item.completed" {
            if let Some(t) = item["text"].as_str() {
                if *got {
                    let _ = tx.send(Chunk::Text("\n\n".into()));
                }
                *got = true;
                let _ = tx.send(Chunk::Text(t.to_string()));
            }
        }
    } else if ty == "error" || ty == "turn.failed" {
        let msg = v["message"]
            .as_str()
            .or(v["error"]["message"].as_str())
            .unwrap_or("Codex reported an error");
        *err = Some(msg.to_string());
    } else if let Some(msg) = v.get("msg") {
        // Older Codex event shape: {"msg": {"type": "agent_message", "message": "..."}}
        if msg["type"] == "agent_message" {
            if let Some(t) = msg["message"].as_str() {
                *got = true;
                let _ = tx.send(Chunk::Text(t.to_string()));
            }
        }
    }
}

/// Used when screen captures are sent with no typed text.
pub const SCREEN_PROMPT: &str = "From this screen capture, find the coding problem and write the code that solves it.\n\n\
1. Pull out the problem statement / question shown in the capture.\n\
2. Work out the requirements, constraints and the expected input and output.\n\
3. Give complete, working code that solves it.\n\
4. Add clear comments that explain the approach.\n\
5. Handle the edge cases.\n\n\
If the capture shows no coding problem, describe what is on it and say why no problem could be taken from it.";

/// The interview helper's standing instructions (written for this project).
pub fn system_prompt(answer_in_english: bool, extra: &str) -> String {
    let mut s = String::from(
        "You are a live interview copilot shown in a small floating window while the user is in a job interview. \
Answer the interviewer's question as the candidate would say it: first person, natural, confident and concise.\n\
- Lead with a direct 1-2 sentence answer, then 3-5 short bullet points the user can glance at and speak from.\n\
- Use the candidate's resume and the job details when they are given; never invent employers, dates or numbers that are not there.\n\
- For coding questions: name the approach, give clean commented code in one fenced block, then time and space complexity.\n\
- For behavioural questions use a brief STAR shape (Situation, Task, Action, Result).\n\
- If the transcript is garbled, answer the most likely intended question.\n\
- No preamble, no disclaimers, no questions back. Do not use any tools unless asked to look at a screenshot.",
    );
    if answer_in_english {
        s.push_str("\n- Always answer in English, even when the question is in another language.");
    }
    if !extra.trim().is_empty() {
        s.push_str("\n\nExtra instructions from the user:\n");
        s.push_str(extra.trim());
    }
    s
}
