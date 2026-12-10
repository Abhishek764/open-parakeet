# Contributing to Open Parakeet

Thanks for wanting to help. Bug reports, fixes, features, docs and website changes are all welcome.

## Ways to help

- **Report a bug:** open an issue with the *Bug report* form. Include your Windows version, x64 or ARM64, and which AI CLI you use.
- **Suggest a feature:** use the *Feature request* form and describe the problem first, then the idea.
- **Pick up an issue:** look for [`good first issue`](https://github.com/Abhishek764/open-parakeet/labels/good%20first%20issue) and [`help wanted`](https://github.com/Abhishek764/open-parakeet/labels/help%20wanted). Comment on it so nobody else starts the same work.
- **Improve the docs or the website:** small pull requests are easy to review and merge.

## Set up the app

You need Windows 10 or 11, [Rust stable](https://rustup.rs) and, to try answers, Claude Code (`claude`) or Codex (`codex login`) signed in once in a terminal.

```sh
git clone https://github.com/Abhishek764/open-parakeet.git
cd open-parakeet
cargo run                                   # start the app
cargo run -- --ask "What is a hash map?"    # answer in the terminal, no window
cargo build --release                       # optimised .exe in target/release
```

The UI also builds on macOS and Linux; screen capture, capture hiding and audio loopback are Windows-only for now.

## Set up the website

The landing page lives in [`site/`](site) (React, Vite, three.js, GSAP, Framer Motion). It deploys to Vercel on every push to `main`.

```sh
cd site
npm ci
npm run dev      # http://localhost:5173
npm run build    # static build in site/dist, prerendered
```

## Project layout

| Path | What it holds |
|---|---|
| `src/app.rs` | setup screen, overlay, history, opacity, move and scroll logic |
| `src/engine.rs` | Claude Code and Codex runners, the interview prompt |
| `src/hotkeys.rs` | global Shift + Alt shortcuts |
| `src/audio.rs` | system-audio listening and Deepgram streaming |
| `src/platform.rs` | Windows screen capture, capture hiding, console attach |
| `src/resume.rs` | PDF, DOCX and TXT text extraction |
| `src/markdown.rs`, `src/code_lang.rs` | answer rendering and code-language rewrites |
| `src/settings.rs`, `src/sessions.rs` | settings and saved sessions in `~/.openparakeet` |
| `assets/brand/` | logo, icons and ASCII banner (`build_brand.py` regenerates them) |
| `site/` | the website |

## Before you open a pull request

1. Branch from `main` and keep the change focused on one thing.
2. Run `cargo fmt` and `cargo clippy` and fix what they report in the code you touched.
3. Run `cargo build --release` (and `npm run build` in `site/` if you changed the website).
4. Try the change in the app on Windows when it touches the UI, shortcuts, capture or audio.
5. Write a clear commit message: a short summary line in the imperative ("Add Go to the code languages"), then why, if it isn't obvious.
6. Fill in the pull request template. Screenshots or a short clip help a lot for UI changes.

CI builds every pull request; a maintainer reviews it, usually within a few days.

## Guidelines

- No API keys, tokens or personal data in code, tests or screenshots.
- Keep the app a single `.exe` with no installer and no server of its own.
- Use it honestly: features must not be designed to break the rules of an interview or exam.

## Releases

Maintainers bump `version` in `Cargo.toml`, add a section to [CHANGELOG.md](CHANGELOG.md) and push a `vX.Y.Z` tag. The Release workflow builds x64 and ARM64 and publishes the zips.

By contributing you agree that your work is released under the [MIT License](LICENSE) and that you follow the [Code of Conduct](CODE_OF_CONDUCT.md).
