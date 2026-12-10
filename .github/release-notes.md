## Download

| Your PC | File |
|---|---|
| Intel or AMD (most Windows PCs) | `open-parakeet-windows-x64.zip` |
| Snapdragon / ARM (Copilot+ PCs, Surface Pro X) | `open-parakeet-windows-arm64.zip` |

Unzip and run `open-parakeet.exe`. No installer. Not sure which one? Settings → System → About → *System type*.

Windows SmartScreen will warn on first run because the `.exe` is not code-signed yet: choose **More info → Run anyway**, or build from source with `cargo build --release`.

You need Claude Code (`claude`) or Codex (`codex login`) signed in once in a terminal. Website: https://open-parakeet.vercel.app

Checksums are in `SHA256SUMS.txt`.
