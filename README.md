# GraNazi

> **Local-first, privacy-compliant desktop grammar assistant** — a self-hosted alternative to Grammarly built on [Tauri v2](https://tauri.app/) (Rust + TypeScript) with local AI via [Ollama](https://ollama.com/).

<p align="left">
  <img src="https://img.shields.io/badge/Status-Phase%201%20(MVP)-yellow?style=flat-square" />
  <img src="https://img.shields.io/badge/Stack-Tauri%20v2%20%7C%20Rust%20%7C%20TypeScript-informational?style=flat-square" />
  <img src="https://img.shields.io/badge/AI-Ollama%20(local)-blueviolet?style=flat-square" />
  <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS-lightgrey?style=flat-square" />
  <img src="https://img.shields.io/badge/License-MIT-green?style=flat-square" />
</p>

**Author:** [Anas Semesmieh](https://anas.semesmieh.com) · [GitHub](https://github.com/AnasSemesmieh) · [LinkedIn](https://www.linkedin.com/in/anassemesmieh/)

---

## What is GraNazi?

GraNazi is a **system-tray desktop application** that monitors focused text fields system-wide and suggests grammar, clarity, and tone corrections — entirely on-device. No telemetry. No cloud. No subscriptions.

It works by connecting to a locally running [Ollama](https://ollama.com/) instance and using small, fast models (like `phi3:mini` or `gemma2:2b`) to analyze text in real time.

```
┌────────────────────────────────────────────────────┐
│                GraNazi (Tauri v2)                   │
│                                                    │
│  Rust Backend                                      │
│  ┌────────────────┐  ┌──────────────┐              │
│  │ Focus Monitor  │  │ Ollama Client│              │
│  │ (UIAutomation /│  │ POST /api/   │              │
│  │  AXUIElement)  │  │  generate    │              │
│  └───────┬────────┘  └──────┬───────┘              │
│          │  Orchestrator    │                      │
│          │  (idle detect,   │                      │
│          │   state machine) │                      │
│          └──────────────────┘                      │
│                     │ Tauri Events                 │
│  Frontend (TypeScript)                             │
│  ┌────────────────────────────────────────────┐    │
│  │ Dashboard: Analytics │ History │ Settings  │    │
│  └────────────────────────────────────────────┘    │
│                                                    │
│  System Tray: toggle on/off · open dashboard       │
└────────────────────────────────────────────────────┘
              │ HTTP localhost:11434
              ▼
       ┌─────────────┐
       │   Ollama    │
       │ (local LLM) │
       └─────────────┘
```

---

## Features

- 🔒 **100% local** — all AI inference runs via Ollama on your machine
- ⌨️ **Global hotkey** (`Ctrl+Shift+G`) — select text in any app, press hotkey, get suggestions
- 🧠 **Dual correction pipeline** — structured JSON from LLM, with Myers diff fallback via the [`similar`](https://crates.io/crates/similar) crate
- 📊 **Dashboard** — analytics, history, category breakdown (grammar / clarity / tone)
- 💾 **SQLite persistence** — all corrections and sessions stored locally at `%APPDATA%\granazi\`
- ⚙️ **Configurable** — Ollama endpoint, model selection, tone preference, idle timeout, ignored apps
- 🪟 **System tray** — toggle monitoring, open dashboard, quit — all from the tray

---

## Architecture

### Rust Backend (`src-tauri/src/`)

| Module | Responsibility |
|--------|---------------|
| `lib.rs` | App entry, Tauri commands, tray setup, global hotkey handler |
| `config.rs` | Settings struct, load/save to `%APPDATA%\granazi\config.json` |
| `db.rs` | SQLite schema, correction history, analytics queries via `rusqlite` |
| `orchestrator.rs` | State machine: `Idle → WaitingForPause → Checking → HasResults` |
| `ai/ollama.rs` | Async Ollama HTTP client, structured JSON parsing |
| `ai/diff.rs` | Myers diff via `similar` — converts full-text corrections to char-offset ranges |
| `accessibility/mod.rs` | Traits: `FocusMonitor`, `TextReader`, `TextWriter` |
| `accessibility/windows.rs` | Windows UIAutomation bindings (Phase 2) |
| `accessibility/macos.rs` | macOS AXUIElement bindings (Phase 2) |

### TypeScript Frontend (`src/`)

Single-page dashboard with three tabs:
- **Dashboard** — analytics stats, category breakdown bars, "Try It" manual text checker
- **History** — searchable correction log from SQLite (app name, timestamp, original → suggestion)
- **Settings** — Ollama endpoint, model selector (live from `/api/tags`), tone, idle timeout, clipboard fallback toggle

---

## Technology Stack

| Layer | Technology |
|-------|-----------|
| Desktop framework | [Tauri v2](https://tauri.app/) |
| Backend language | Rust 2021 |
| Frontend | TypeScript + Vite (vanilla, no heavy frameworks) |
| Local AI | [Ollama](https://ollama.com/) — any compatible model |
| Database | SQLite via `rusqlite` (bundled) |
| Diff engine | [`similar`](https://crates.io/crates/similar) crate (Myers diff) |
| Keyboard simulation | [`enigo`](https://crates.io/crates/enigo) |
| Clipboard | [`arboard`](https://crates.io/crates/arboard) |
| HTTP client | `reqwest` + Tokio |
| Windows accessibility | `uiautomation` + `windows-rs` |
| macOS accessibility | `core-foundation` + `cocoa` |

---

## Getting Started

### Prerequisites

- **Node.js** LTS (18+)
- **Rust** toolchain via [rustup](https://rustup.rs/)
- **Visual Studio 2022 Build Tools** with "Desktop development with C++" workload (Windows)
- **[Ollama](https://ollama.com/)** installed and running locally
- At least one Ollama model pulled:

```bash
ollama pull phi3:mini     # recommended for speed
# or
ollama pull gemma2:2b
ollama pull llama3.2:3b
```

### Install & Run (Development)

```bash
# Clone the repo
git clone https://github.com/AnasSemesmieh/GraNazi.git
cd GraNazi/granazi-app

# Install JS dependencies
npm install

# Start dev mode (Vite + Rust hot reload)
npm run tauri dev
```

On first launch, the app starts in the **system tray** (no window shown). Right-click the tray icon to open the dashboard or toggle monitoring.

### Build for Production

```bash
# Frontend bundle
npm run build

# Full desktop installer (.msi on Windows, .dmg on macOS)
npm run tauri build
```

Outputs are placed in `src-tauri/target/release/bundle/`.

### Run Backend Tests

```bash
cd granazi-app/src-tauri
cargo test
```

---

## Usage

### Hotkey Capture (Works Today)

1. Select any text in any app
2. Press **`Ctrl+Shift+G`**
3. GraNazi copies the selected text, sends it to Ollama, and shows corrections in the dashboard

### Manual Check (Dashboard)

1. Open dashboard from the tray icon
2. Go to the **Dashboard** tab
3. Type or paste text in the "Try It" section
4. Click **Check Text**

### Apply a Correction

When corrections are shown, each card has an **Apply** button. Clicking it:
1. Copies the suggestion to clipboard
2. Hides the GraNazi window
3. Simulates `Ctrl+V` to paste into the originating app

---

## Correction Pipeline

```
User text
   │
   ├─► Ollama: "Return JSON array of corrections with offsets"
   │       │
   │       ├─ JSON parse success ──► structured corrections with precise char offsets
   │       │
   │       └─ JSON parse fails ───► fallback:
   │               "Rewrite with corrections applied"
   │               → Myers diff → derive char-offset corrections
   │
   └─► Corrections displayed in dashboard / overlay
```

Each correction carries:
```json
{
  "offset": 5,
  "length": 3,
  "original": "has",
  "suggestion": "have",
  "explanation": "Subject-verb agreement",
  "category": "grammar"
}
```

Categories: `grammar` · `clarity` · `tone`

---

## Data & Storage

All data stays **on your machine**:

| Data | Location (Windows) |
|------|-------------------|
| Config | `%APPDATA%\granazi\config.json` |
| SQLite DB | `%APPDATA%\granazi\history.db` |
| macOS config | `~/Library/Application Support/granazi/` |

---

## Roadmap

### ✅ Phase 1 — Foundation (Current)

- [x] Tauri v2 project scaffolding
- [x] System tray with toggle, dashboard, quit
- [x] Global hotkey (`Ctrl+Shift+G`) → clipboard capture → Ollama check
- [x] Ollama HTTP client with structured JSON + diff fallback
- [x] SQLite history + analytics (acceptance rate, category breakdown)
- [x] Dashboard UI (analytics, history, settings)
- [x] Config persistence (`%APPDATA%\granazi\config.json`)
- [x] Apply correction via clipboard + simulated paste
- [x] Backend unit tests for diff engine

### 🔜 Phase 2 — Active Accessibility Monitoring

- [ ] Windows UIAutomation: subscribe to focus events, read/write `ValuePattern`
- [ ] macOS AXUIElement: `AXObserver` for focus, `AXValue` read/write
- [ ] Orchestrator polling loop (500ms) with 2s idle timer
- [ ] Floating overlay widget near caret (badge + expand/dismiss)
- [ ] Caret position detection for overlay placement

### 📋 Phase 3 — Browser Extension

- [ ] Browser extension (Chrome/Firefox) for web-based text fields
- [ ] Integration bridge between desktop app and extension

---

## Known Limitations

- **Passive monitoring not active yet** — UIAutomation/AXUIElement modules are scaffolded but return stubs. Use the `Ctrl+Shift+G` hotkey flow or the manual "Try It" panel for now.
- **Floating overlay** — not yet implemented; corrections appear in the dashboard window.
- **Electron app support** — apps like VS Code, Slack, Discord have partial accessibility support; clipboard fallback is the recommended path.

---

## Contributing

PRs welcome. The project follows the structure in `plan.md` at the repo root.

```bash
git clone https://github.com/AnasSemesmieh/GraNazi.git
cd GraNazi/granazi-app
npm install
npm run tauri dev
```

---

## License

MIT — see [LICENSE](LICENSE) for details.

---

**Author:** Anas Semesmieh  
Engineering Manager · Solutions Architect · Homelab Enthusiast  
🌐 [anas.semesmieh.com](https://anas.semesmieh.com) · 💼 [LinkedIn](https://www.linkedin.com/in/anassemesmieh/) · 🐙 [GitHub](https://github.com/AnasSemesmieh)
