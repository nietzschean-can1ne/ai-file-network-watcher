# AI File and Network Watcher

Monitors all folders, files, and network API calls made by AI tools (Kiro, Orca, Claude, Cursor, Copilot, Codex, Gemini, Continue, Roo, Aider, and 40+ more) on Windows, macOS, and Linux. Built with Rust + Tauri + React.

## Prerequisites

- [Rust](https://rustup.rs/) (stable)
- [Node.js](https://nodejs.org/) 18+
- [WebView2](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) (pre-installed on Windows 11)

## Setup

```powershell
# 1. Install Node dependencies
npm install

# 2. Run in dev mode (hot reload)
npm run tauri dev

# 3. Build a release binary
npm run tauri build
```

The release installer will be at `src-tauri/target/release/bundle/`.

## Download

Get installers from the [Releases](../../releases) page:

| System | File |
| --- | --- |
| Windows (x64) | `*_windows_x64-setup.exe` (or `*_windows_x64.msi`) |
| macOS (Apple silicon and Intel) | `*_macos_universal.dmg` |
| Linux (x64) | `*_linux_x64.AppImage` or `*_linux_x64.deb` |

Installers are **unsigned**: Windows SmartScreen will warn ("More info" > "Run anyway"), and on macOS you must right-click the app > Open the first time. Verify downloads against `SHA256SUMS.txt`.

## Cutting a release

1. Bump `version` in `src-tauri/tauri.conf.json` (also `package.json` and `src-tauri/Cargo.toml`) and merge to `master`.
2. Tag and push: `git tag v0.2.0 && git push origin v0.2.0`.

The `Release` workflow fails if the tag differs from the `tauri.conf.json` version, builds all platforms, and publishes a pre-release with all installers and `SHA256SUMS.txt` only if every build succeeds. To test the build without publishing, run the `Release` workflow manually (Actions > Release > Run workflow); it uploads the installers as artifacts only.

## What it monitors

On first launch, the app auto-detects which AI tool directories exist in your home folder and starts watching all of them. The full list includes:

- **Kiro / Orca**: `~/.kiro`, `~/.kiro-shared`, `~/.orca`, `~/orca`
- **Claude**: `~/.claude`, `~/Claude`
- **Cursor**: `~/.cursor`
- **Copilot**: `~/.copilot`
- **Codex**: `~/.codex`
- **Gemini**: `~/.gemini`
- **Continue**: `~/.continue`
- **Roo**: `~/.roo`
- **Aider**: `~/.aider-desk`
- **Augment**: `~/.augment`
- **Codeium**: `~/.codeium`
- **Tabnine**: `~/.tabnine`
- **Qwen**: `~/.qwen`
- **Ollama**: `~/.ollama`
- **OpenHands**: `~/.openhands`
- **Grok / Grokbot**: `~/.grok`, `~/.grokbot`
- **Lingma, Trae, Zencoder, Kilocode, Junie, Codebuddy, Factory, Forge, Neovate, Rovodev**, and more
- Any path you add manually in Settings

## Features

- **Live event feed** — real-time stream of create/modify/delete events, filterable by tool
- **Stats dashboard** — total events, activity by tool (bar chart), breakdown by event type
- **Settings** — add/remove watch paths, clear event history
- **System tray** — runs in background, click tray icon to show dashboard
- **SQLite storage** — all events persisted locally at `events.db` in the Tauri app data dir (on Windows `%APPDATA%\com.aifilenetworkwatcher.app\`, derived from the bundle identifier)

## Project structure

```
├── src/                    # React + TypeScript frontend
│   ├── components/
│   │   ├── Feed.tsx        # Live event feed
│   │   ├── Stats.tsx       # Statistics dashboard
│   │   └── SettingsPanel.tsx
│   ├── App.tsx
│   ├── api.ts              # Tauri invoke wrappers
│   └── types.ts
├── src-tauri/              # Rust backend
│   ├── src/
│   │   ├── lib.rs          # App setup, tray, state
│   │   ├── main.rs         # Entry point
│   │   ├── watcher.rs      # notify-based file watching
│   │   ├── attribution.rs  # Path → tool name mapping
│   │   ├── config.rs       # Default watch paths (auto-detected)
│   │   ├── db.rs           # SQLite via rusqlite
│   │   └── commands.rs     # Tauri commands (IPC)
│   ├── Cargo.toml
│   └── tauri.conf.json
└── package.json
```
