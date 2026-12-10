# Security policy

## Supported versions

Only the latest release gets security fixes.

## Reporting a vulnerability

Please do **not** open a public issue. Use GitHub's private reporting instead:
[Report a vulnerability](https://github.com/Abhishek764/open-parakeet/security/advisories/new).

Include what is affected, how to reproduce it and the impact you expect. You will get a reply within a week, and credit in the release notes if you want it.

## What to know about the app

- It runs the Claude Code or Codex CLI already on your PC; it holds no API key for them.
- The optional Deepgram key is stored in the Windows Credential Manager, never in a plain file.
- Resume and job text stay in memory; saved sessions live in `~/.openparakeet` on your PC.
- The released `.exe` is not code-signed yet. Check downloads against `SHA256SUMS.txt` on the release page.
