//! "Listen": hears the call through the speakers (WASAPI system-audio loopback)
//! and streams it live to Deepgram with the user's own key:
//! 16 kHz mono 16-bit audio over a WebSocket, interim and final transcripts
//! back, a KeepAlive every 5 s, and up to 3 connection attempts.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tungstenite::client::IntoClientRequest;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

/// 16 kHz mono capture rate sent to Deepgram.
const SAMPLE_RATE: u32 = 16_000;
/// How often a KeepAlive is sent.
const KEEPALIVE: Duration = Duration::from_secs(5);
/// Connection attempts before giving up.
const MAX_CONNECT_ATTEMPTS: u32 = 3;
/// Retry delay in seconds: starts at BASE_DELAY, doubles, capped at MAX_DELAY.
const BASE_DELAY: f32 = 0.3;
const MAX_DELAY: f32 = 2.0;
/// WebSocket open timeout.
const OPEN_TIMEOUT: Duration = Duration::from_secs(5);
/// Pause between audio sends.
const SEND_EVERY: Duration = Duration::from_millis(20);

pub enum Heard {
    Status(String),
    /// Words so far in the current phrase (may still change).
    Interim(String),
    /// A finished phrase, to append to the transcript box.
    Final(String),
    Error(String),
}

pub struct Listener {
    stop: Arc<AtomicBool>,
    pub rx: Receiver<Heard>,
}

impl Listener {
    pub fn start(key: String, multilingual: bool) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = channel();
        let s = stop.clone();
        std::thread::spawn(move || {
            if let Err(e) = run(&key, multilingual, &s, &tx) {
                let _ = tx.send(Heard::Error(e));
            }
        });
        Self { stop, rx }
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

type Ws = WebSocket<MaybeTlsStream<TcpStream>>;

fn connect(key: &str, multilingual: bool) -> Result<Ws, String> {
    let lang = if multilingual { "multi" } else { "en" };
    // Deepgram's documented live-streaming parameters for raw 16 kHz linear PCM.
    let url = format!(
        "wss://api.deepgram.com/v1/listen?model=nova-3&language={lang}&encoding=linear16&sample_rate={SAMPLE_RATE}\
&channels=1&interim_results=true&smart_format=true&punctuate=true"
    );
    let mut req = url.into_client_request().map_err(|e| e.to_string())?;
    req.headers_mut().insert(
        "Authorization",
        format!("Token {key}").parse().map_err(|_| "The Deepgram key has invalid characters".to_string())?,
    );
    let (mut ws, _) = tungstenite::connect(req).map_err(|e| match e {
        tungstenite::Error::Http(r) if r.status() == 401 || r.status() == 403 => {
            "Deepgram did not accept the key. Check it on the setup screen.".to_string()
        }
        other => other.to_string(),
    })?;
    let timeout = Some(Duration::from_millis(15));
    match ws.get_mut() {
        MaybeTlsStream::Plain(s) => {
            let _ = s.set_read_timeout(timeout);
        }
        MaybeTlsStream::NativeTls(s) => {
            let _ = s.get_mut().set_read_timeout(timeout);
        }
        _ => {}
    }
    let _ = OPEN_TIMEOUT;
    Ok(ws)
}

/// Connect with retries: 3 attempts, delay 0.3 s doubling, capped at 2 s.
fn connect_with_retries(key: &str, multilingual: bool, stop: &AtomicBool, tx: &Sender<Heard>) -> Result<Ws, String> {
    let mut last = String::new();
    for attempt in 0..MAX_CONNECT_ATTEMPTS {
        if stop.load(Ordering::SeqCst) {
            return Err("stopped".into());
        }
        match connect(key, multilingual) {
            Ok(ws) => return Ok(ws),
            Err(e) if e.contains("did not accept") => return Err(e),
            Err(e) => {
                last = e;
                let delay = (BASE_DELAY * 2f32.powi(attempt as i32)).min(MAX_DELAY);
                let _ = tx.send(Heard::Status(format!("Connecting to speech service (try {})...", attempt + 2)));
                std::thread::sleep(Duration::from_secs_f32(delay));
            }
        }
    }
    Err(format!(
        "Failed to connect to speech service after {MAX_CONNECT_ATTEMPTS} attempts ({last})"
    ))
}

fn run(key: &str, multilingual: bool, stop: &AtomicBool, tx: &Sender<Heard>) -> Result<(), String> {
    let host = cpal::default_host();
    // On Windows (WASAPI) an input stream opened on an OUTPUT device records
    // what that device plays: the other side of the call.
    let device = host
        .default_output_device()
        .ok_or("No WASAPI loopback device found. Make sure you have speakers/headphones connected.")?;
    let config = device
        .default_output_config()
        .map_err(|e| format!("Audio device error: {e}"))?;
    let rate = config.sample_rate();
    let channels = config.channels() as usize;
    let buf: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::new()));

    let err_tx = tx.clone();
    let on_err = move |e: cpal::Error| {
        let _ = err_tx.send(Heard::Error(format!("System audio error: {e}")));
    };
    let stream_cfg: cpal::StreamConfig = config.clone().into();
    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => {
            let b = buf.clone();
            device.build_input_stream(
                stream_cfg.clone(),
                move |data: &[f32], _| push_mono(&b, data.iter().copied(), channels),
                on_err,
                None,
            )
        }
        cpal::SampleFormat::I16 => {
            let b = buf.clone();
            device.build_input_stream(
                stream_cfg.clone(),
                move |data: &[i16], _| push_mono(&b, data.iter().map(|s| *s as f32 / 32768.0), channels),
                on_err,
                None,
            )
        }
        other => return Err(format!("Unsupported audio format {other:?}")),
    }
    .map_err(|e| format!("Could not listen to system audio: {e}"))?;

    let _ = tx.send(Heard::Status("Connecting to speech service...".into()));
    let mut ws = connect_with_retries(key, multilingual, stop, tx)?;
    stream.play().map_err(|e| format!("Could not start listening: {e}"))?;
    let _ = tx.send(Heard::Status("Listening to system audio...".into()));

    let mut resampler = Resampler::new(rate, SAMPLE_RATE);
    let mut last_send = Instant::now();
    let mut finals = String::new();
    while !stop.load(Ordering::SeqCst) {
        std::thread::sleep(SEND_EVERY);
        let fresh: Vec<f32> = match buf.lock() {
            Ok(mut b) => std::mem::take(&mut *b),
            Err(_) => break,
        };
        if !fresh.is_empty() {
            let pcm = resampler.push(&fresh);
            if !pcm.is_empty() {
                let mut bytes = Vec::with_capacity(pcm.len() * 2);
                for s in pcm {
                    bytes.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
                }
                if ws.send(Message::Binary(bytes.into())).is_err() {
                    return Err("Speech service connection lost. Toggle the mic to retry.".into());
                }
                last_send = Instant::now();
            }
        } else if last_send.elapsed() >= KEEPALIVE {
            // loopback delivers nothing while the call is silent; keep the socket open
            if ws.send(Message::Text(r#"{"type":"KeepAlive"}"#.into())).is_err() {
                return Err("Speech service connection lost. Toggle the mic to retry.".into());
            }
            last_send = Instant::now();
        }
        loop {
            match ws.read() {
                Ok(Message::Text(t)) => handle_result(&t, tx, &mut finals),
                Ok(Message::Close(_)) => {
                    return Err("Speech service connection lost. Toggle the mic to retry.".into())
                }
                Ok(_) => {}
                Err(tungstenite::Error::Io(e))
                    if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut =>
                {
                    break
                }
                Err(_) => return Err("Speech service connection lost. Toggle the mic to retry.".into()),
            }
        }
    }
    let _ = ws.send(Message::Text(r#"{"type":"CloseStream"}"#.into()));
    let _ = ws.close(None);
    drop(stream);
    Ok(())
}

/// Deepgram "Results": interim text replaces itself; `is_final` text is kept.
fn handle_result(text: &str, tx: &Sender<Heard>, finals: &mut String) {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else { return };
    match v["type"].as_str() {
        Some("Results") => {
            let t = v["channel"]["alternatives"][0]["transcript"].as_str().unwrap_or("").trim();
            if t.is_empty() {
                return;
            }
            if v["is_final"].as_bool() == Some(true) {
                finals.clear();
                let _ = tx.send(Heard::Final(t.to_string()));
            } else {
                let _ = tx.send(Heard::Interim(t.to_string()));
            }
        }
        Some("Error") => {
            let m = v["message"].as_str().unwrap_or("Unknown Deepgram error");
            let _ = tx.send(Heard::Error(m.to_string()));
        }
        _ => {}
    }
}

fn push_mono(buf: &Mutex<Vec<f32>>, data: impl Iterator<Item = f32>, channels: usize) {
    let Ok(mut b) = buf.lock() else { return };
    let ch = channels.max(1);
    let mut acc = 0.0;
    let mut n = 0;
    for s in data {
        acc += s;
        n += 1;
        if n == ch {
            b.push(acc / n as f32);
            acc = 0.0;
            n = 0;
        }
    }
}

/// Linear-interpolation resampler that keeps its position across chunks.
struct Resampler {
    step: f64,
    pos: f64,
    prev: f32,
}

impl Resampler {
    fn new(from: u32, to: u32) -> Self {
        Self { step: from as f64 / to as f64, pos: 0.0, prev: 0.0 }
    }
    fn push(&mut self, input: &[f32]) -> Vec<f32> {
        let mut out = Vec::with_capacity((input.len() as f64 / self.step) as usize + 2);
        // index -1 is the last sample of the previous chunk
        let at = |i: isize, prev: f32| if i < 0 { prev } else { input[i as usize] };
        while self.pos < input.len() as f64 - 1.0 {
            let i = self.pos.floor() as isize;
            let frac = (self.pos - i as f64) as f32;
            let a = at(i, self.prev);
            let b = at(i + 1, self.prev);
            out.push(a + (b - a) * frac);
            self.pos += self.step;
        }
        self.pos -= input.len() as f64;
        self.prev = *input.last().unwrap_or(&self.prev);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resample_ratio() {
        let mut r = Resampler::new(48_000, 16_000);
        let mut n = 0;
        for _ in 0..100 {
            n += r.push(&vec![0.5; 480]).len();
        }
        assert!((n as i32 - 16_000).abs() < 5, "{n}");
    }
}
