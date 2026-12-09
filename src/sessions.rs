//! Past sessions: the questions and answers of each session, kept in
//! ~/.openparakeet/sessions so they can be read again from the setup screen.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Most answers kept per session (ConversationConstants.DEFAULT_MAX_HISTORY).
pub const MAX_HISTORY: usize = 50;

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Entry {
    pub question: String,
    pub answer: String,
    #[serde(default)]
    pub from_screen: bool,
    /// Code-language versions of `answer`.
    #[serde(default)]
    pub lang_variants: std::collections::BTreeMap<String, String>,
    /// Which version is shown (`selected_lang`); None = the base answer.
    #[serde(default)]
    pub selected_lang: Option<String>,
}

impl Entry {
    /// The answer as currently shown / sent back to the AI
    /// (lang_variants[selected_lang], or the base answer).
    pub fn shown(&self) -> &str {
        self.selected_lang
            .as_ref()
            .and_then(|l| self.lang_variants.get(l))
            .map(|s| s.as_str())
            .unwrap_or(&self.answer)
    }
}

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Session {
    pub started_unix: u64,
    pub engine: String,
    pub company: String,
    pub entries: Vec<Entry>,
}

fn dir() -> PathBuf {
    crate::settings::dir().join("sessions")
}

pub fn save(s: &Session) {
    if s.entries.is_empty() {
        return;
    }
    let _ = std::fs::create_dir_all(dir());
    if let Ok(text) = serde_json::to_string_pretty(s) {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        let _ = std::fs::write(dir().join(format!("{}-{nanos:09}.json", s.started_unix)), text);
    }
}

/// Newest first.
pub fn list() -> Vec<Session> {
    let mut out: Vec<Session> = std::fs::read_dir(dir())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().map(|x| x == "json").unwrap_or(false))
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .filter_map(|t| serde_json::from_str(&t).ok())
        .collect();
    out.sort_by(|a: &Session, b: &Session| b.started_unix.cmp(&a.started_unix));
    out
}

pub fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// "2026-12-09 14:05" in UTC, without pulling in a date library.
pub fn format_time(unix: u64) -> String {
    let days = (unix / 86_400) as i64;
    let secs = unix % 86_400;
    // civil-from-days (Howard Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02} UTC", secs / 3600, (secs % 3600) / 60)
}
