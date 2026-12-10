<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/lockup-dark.svg">
    <img src="assets/brand/lockup-light.svg" width="420" alt="Open Parakeet">
  </picture>
</p>

<p align="center">
  <a href="https://open-parakeet.vercel.app"><b>Website</b></a> ·
  <a href="https://github.com/Abhishek764/open-parakeet/releases/latest/download/open-parakeet-windows-x64.zip">Download for Windows x64</a> ·
  <a href="https://github.com/Abhishek764/open-parakeet/releases/latest/download/open-parakeet-windows-arm64.zip">Download for Windows ARM64</a>
</p>

<p align="center">
  <a href="https://github.com/Abhishek764/open-parakeet/actions/workflows/ci.yml"><img src="https://github.com/Abhishek764/open-parakeet/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/Abhishek764/open-parakeet/releases/latest"><img src="https://img.shields.io/github/v/release/Abhishek764/open-parakeet" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3dd68c" alt="MIT License"></a>
  <a href="CONTRIBUTING.md"><img src="https://img.shields.io/badge/PRs-welcome-3dd68c" alt="PRs welcome"></a>
</p>

# Open Parakeet

An open-source, floating AI interview copilot for Windows, written in Rust.
It answers with the **Claude Code** or **OpenAI Codex** command-line tool you already have
signed in — no API keys to paste, no subscription, no middle-man server.

<p>
  <img src="docs/setup.png" width="360" alt="Setup screen">
  <img src="docs/overlay.png" width="430" alt="Floating overlay with an answer">
</p>

## What it does

- **Setup screen** — add your resume (PDF, DOCX or TXT), the company, the job description
  (paste or attach a file) and any extra instructions. Pick Claude Code or Codex and a model.
- **Floating overlay** — a borderless, always-on-top window (700 px wide) with two boxes: what the
  interviewer said (live transcript) and a box for typed questions. Ask uses the typed box if it has
  text, otherwise the transcript. Answers render with headings, bullets and code blocks, keep a
  history of 50 (previous / next), and a new question replaces one still being answered.
- **Analyze screen** — grab the screen, drag a rectangle around the part you want (Escape cancels),
  attach up to 7 captures, and the AI solves the coding problem or question on them.
- **Code in your language** — when an answer has code, Py / C++ / Java / JS buttons rewrite it in
  that language; each version is kept so switching back is instant.
- **Live listening (optional)** — hears the call through your speakers (system-audio loopback) and
  streams it to Deepgram with *your own* key; words appear live and finished sentences land in the
  transcript box.
- **Global shortcuts** — work while Zoom / Meet / Teams has focus (`Shift + Alt + key`):

  | Key | Action | Key | Action |
  |---|---|---|---|
  | A | Ask AI | S | Capture & analyze screen |
  | D | Erase input box | H | Collapse / expand |
  | [ / ] | Previous / next answer | W / X | Scroll answer up / down |
  | I J K L | Move overlay | − / = | Less / more opaque (hold to ramp) |
  | 0 | Hide instantly | 9 | Restore to readable |

- **Opacity, size, collapse** — fade the overlay, resize it, or shrink it to a 48 px button.
- **Hide from screen sharing** — optional; uses Windows' `WDA_EXCLUDEFROMCAPTURE`
  (Windows 10 2004 or newer) so the overlay is left out of captures.
- **Previous sessions** — questions and answers are saved locally to `~/.openparakeet/sessions`.

Please use it honestly and follow the rules of any interview or exam you take part in.

## Requirements

- Windows 10/11 (the UI also builds on macOS/Linux; screen capture, capture hiding and loopback
  listening are Windows-only for now).
- At least one AI CLI, signed in once in a terminal:
  - Claude Code: `npm i -g @anthropic-ai/claude-code`, then run `claude`
  - Codex: `npm i -g @openai/codex`, then run `codex login`
- Optional: a [Deepgram](https://deepgram.com) key for live listening (stored in the Windows
  Credential Manager, never in a plain file).

## Build and run

```sh
cargo build --release
./target/release/open-parakeet
```

Handy extras:

```sh
open-parakeet --ask "What is a hash map?"                 # answer in the terminal (Claude)
open-parakeet --ask "Explain this" --image shot.png --engine codex
open-parakeet --screenshot window.png                     # draw ~120 frames, save the window, exit
```

## How it talks to the AI

Each question starts one CLI run in a private empty folder (`~/.openparakeet/work`), with the
prompt sent on stdin:

- Claude Code: `claude -p --output-format stream-json --include-partial-messages --tools ""`
  (`--tools Read` only when a screenshot must be opened). Answers stream in token by token.
- Codex: `codex exec --json --ephemeral -s read-only [-i screenshot.png] -`.

Your resume and job details stay in memory for the session and are only sent to the AI you chose.

## Project layout

| File | What it holds |
|---|---|
| `src/app.rs` | setup screen, overlay, history, opacity/move/scroll logic |
| `src/engine.rs` | Claude Code / Codex runners and the interview prompt |
| `src/hotkeys.rs` | global shortcuts |
| `src/audio.rs` | system-audio listening + Deepgram |
| `src/platform.rs` | Windows screen capture and capture hiding |
| `src/resume.rs` | PDF / DOCX / TXT text extraction |

## Contributing

Contributions are welcome: bug reports, fixes, features, docs and the website.
Start with [CONTRIBUTING.md](CONTRIBUTING.md), look for
[good first issues](https://github.com/Abhishek764/open-parakeet/labels/good%20first%20issue),
and please follow the [Code of Conduct](CODE_OF_CONDUCT.md).
Security problems go through [SECURITY.md](SECURITY.md), not public issues.

## License

MIT — see [LICENSE](LICENSE).
