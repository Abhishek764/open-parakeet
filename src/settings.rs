//! Settings that survive a restart, stored in ~/.openparakeet/settings.json.
//!
//! Session details (resume, company, job description) are kept in memory only,
//! so nothing private about an interview is written to disk.
//! The optional Deepgram key is kept in the OS credential store, never in the JSON.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::engine::Engine;

const KEYRING_SERVICE: &str = "open-parakeet";
const KEYRING_USER: &str = "deepgram";

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub engine: Engine,
    /// Model name passed to the CLI. Empty = the CLI's own default.
    pub claude_model: String,
    pub codex_model: String,
    /// Optional: your own Deepgram key for listening to the call audio.
    /// Lives in the OS credential store; skipped when writing the JSON file.
    #[serde(skip)]
    pub deepgram_key: String,
    /// true = transcribe any language, false = English only.
    pub multilingual: bool,
    /// Ask the AI to always answer in English.
    pub answer_in_english: bool,
    /// Keep the overlay out of screen shares and recordings (Windows 10 2004+).
    pub hide_from_capture: bool,
    /// Turn the Shift+Alt global shortcuts on or off.
    pub hotkeys_enabled: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            engine: Engine::Claude,
            claude_model: String::new(),
            codex_model: String::new(),
            deepgram_key: String::new(),
            multilingual: true,
            answer_in_english: true,
            hide_from_capture: true,
            hotkeys_enabled: true,
        }
    }
}

/// ~/.openparakeet, or a folder next to the program when there is no home folder.
pub fn dir() -> PathBuf {
    match dirs::home_dir() {
        Some(home) => home.join(".openparakeet"),
        None => std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join(".openparakeet")))
            .unwrap_or_else(|| PathBuf::from(".openparakeet")),
    }
}

fn file() -> PathBuf {
    dir().join("settings.json")
}

fn key_entry() -> Option<keyring::Entry> {
    keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER).ok()
}

impl Settings {
    pub fn load() -> Self {
        let mut s: Settings = match std::fs::read_to_string(file()) {
            Ok(text) => match serde_json::from_str(&text) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("[Settings] settings.json unreadable ({e}); using defaults");
                    Settings::default()
                }
            },
            Err(_) => Settings::default(),
        };
        if let Some(entry) = key_entry() {
            if let Ok(k) = entry.get_password() {
                s.deepgram_key = k;
            }
        }
        s
    }

    /// Save; returns a short message when something could not be stored.
    pub fn save(&self) -> Result<(), String> {
        std::fs::create_dir_all(dir()).map_err(|e| format!("Could not create settings folder: {e}"))?;
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = file().with_extension("json.tmp");
        std::fs::write(&tmp, text).map_err(|e| format!("Could not write settings: {e}"))?;
        std::fs::rename(&tmp, file()).map_err(|e| format!("Could not save settings: {e}"))?;
        if let Some(entry) = key_entry() {
            let key = self.deepgram_key.trim();
            let res = if key.is_empty() {
                match entry.delete_credential() {
                    Err(keyring::Error::NoEntry) => Ok(()),
                    other => other,
                }
            } else {
                entry.set_password(key)
            };
            res.map_err(|e| format!("Could not store the Deepgram key securely: {e}"))?;
        }
        Ok(())
    }
}
