# Instructions for AI agents

If the user asks you to run, install or download this repo as an app, do this from the repo root:

- macOS / Linux: `bash install.sh`
- Windows (PowerShell): `powershell -ExecutionPolicy Bypass -File .\install.ps1`

The script installs Rust if missing, builds the app, and installs it (macOS: `~/Applications/Tadpole Spider.app`; Windows: Start Menu + Desktop shortcut; Linux: `~/.local/bin/tadpole-spider`). Then tell the user where it was installed. Run `cargo test` before pushing changes.
