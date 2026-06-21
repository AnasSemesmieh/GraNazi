# GraNazi Desktop App

GraNazi is a desktop-first, local AI writing assistant built with Tauri v2 (Rust backend + TypeScript frontend).

Current implementation status:
- Dashboard, settings, history, and analytics UI are implemented.
- Ollama health check and model listing are implemented.
- Diff-based correction logic is implemented and tested.
- Accessibility capture/write for Windows/macOS is scaffolded (stubs), not fully wired yet.

## Prerequisites

Install the following on Windows:
- Node.js LTS (includes npm)
- Rust toolchain via rustup
- Visual Studio 2022 Build Tools with C++ workload (needed for link.exe)

Ollama:
- Install Ollama
- Start Ollama service locally
- Pull at least one model (example: phi3:mini)

## Project Setup

From the project root (granazi-app):

1. Install JavaScript dependencies
	npm install

2. Verify Rust is available
	rustc --version
	cargo --version

3. Verify Node and npm
	node --version
	npm --version

## Run the App (Development)

Start the full desktop app with frontend + Rust backend hot reload:

npm run tauri dev

Expected startup signals:
- Vite reports a local dev URL (usually http://localhost:1420)
- Cargo compiles and runs target\debug\granazi-app.exe
- Tauri app opens (main dashboard window is hidden on startup by design and intended to be opened from tray in future iterations)

## Build for Production

Build frontend bundle:

npm run build

Build desktop bundle:

npm run tauri build

## Test Commands

Backend tests:

cd src-tauri
cargo test

Current backend unit tests include diff correction tests in src-tauri/src/ai/diff.rs.

## Verified Results (May 27, 2026)

The following checks were run successfully:
- Frontend build
  - Command: npm run build
  - Result: success

- Rust tests
  - Command: cargo test
  - Result: 3 passed, 0 failed (after fixing one brittle test)

- App launch smoke test
  - Command: npm run tauri dev
  - Result: success, app process launched (target\debug\granazi-app.exe)

Notes:
- You will still see warnings about unused accessibility structs/traits. This is expected until OS accessibility monitoring is fully implemented.

## How to Use (Current Build)

1. Launch app in dev mode
	npm run tauri dev

2. Open and use the dashboard UI tabs
	- Dashboard: correction counters and category breakdown
	- History: correction history records from SQLite
	- Settings: Ollama endpoint, model selection, tone, timeout, clipboard fallback, ignored apps

3. Configure Ollama connection in Settings
	- Endpoint default: http://localhost:11434
	- Refresh models to fetch installed Ollama models

4. Save settings
	- Settings are persisted to local config file

5. Monitor health badge
	- Online/offline status reflects Ollama availability

## Data and Storage

Local config path (Windows):
- %APPDATA%\granazi\config.json

Local SQLite database path (Windows):
- %APPDATA%\granazi\history.db

No cloud dependency is required for the current implementation.

## Known Limitations

- System-wide focused text capture and replacement are not active yet (accessibility modules are scaffolds).
- Floating overlay widget behavior is not fully integrated yet.
- Tray-driven workflow is partially implemented and will be expanded.

## Recommended Next Implementation Steps

1. Implement Windows UIAutomation focus monitor and text reader/writer.
2. Wire orchestrator idle checks to real focused-field text events.
3. Add overlay window creation/positioning and apply/dismiss actions.
4. Add integration tests for orchestrator event flow.

---

**Author:** Anas Semesmieh  
Engineering Manager · Solutions Architect · Homelab Enthusiast  
🌐 [anas.semesmieh.com](https://anas.semesmieh.com) · 💼 [LinkedIn](https://www.linkedin.com/in/anassemesmieh/) · 🐙 [GitHub](https://github.com/AnasSemesmieh)
