# Changelog

All notable changes are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- Contributor guide, code of conduct, security policy, issue and pull request templates.
- CI builds the website on every pull request.

## [0.1.0] - 2026-12-10

### Added
- Floating, always-on-top overlay that answers interview questions through the Claude Code or Codex CLI you are signed in to.
- Setup screen for resume (PDF, DOCX, TXT), company, job description and extra instructions, with engine and model pickers.
- Screen capture: drag a box around a question, attach up to 7 captures to one ask.
- Code answers rewritten in Python, C++, Java or JavaScript, each version kept.
- Optional live listening through system-audio loopback and Deepgram, with your own key.
- Global Shift + Alt shortcuts that work while the meeting app has focus.
- Optional hiding from screen shares and recordings (Windows 10 version 2004 or newer).
- History of the last 50 answers; sessions saved to `~/.openparakeet`.
- `open-parakeet --ask` to answer in the terminal, `--help` with the ASCII banner, `--version`.
- Parakeet "P" logo, app icon and version info embedded in the `.exe`.
- Release builds for Windows x64 and ARM64.
- Website at https://open-parakeet.vercel.app.

[Unreleased]: https://github.com/Abhishek764/open-parakeet/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Abhishek764/open-parakeet/releases/tag/v0.1.0
