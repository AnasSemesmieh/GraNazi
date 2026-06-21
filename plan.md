# Plan: GraNazi — Enterprise Grammarly Replacement

## TL;DR
A local-first, privacy-compliant, cross-platform desktop app (Tauri v2 + Rust) that sits in the system tray and passively monitors any focused text field via OS accessibility APIs. When the user pauses typing (2s idle), it reads the text, sends it to a local Ollama instance, and displays a **floating overlay widget** near the caret showing correction count. User clicks to expand, review, and apply corrections — which are written back via accessibility APIs (clipboard fallback if needed). Includes a full dashboard for settings, history, and analytics. Targets both Windows and macOS from day one.

**Roadmap**: Phase 1 = Desktop app (this plan) → Phase 2 = Browser extension → Phase 3 = Integrate both.

---

## Architecture Overview

```
┌────────────────────────────────────────────────────────────────┐
│                    Tauri v2 Application                         │
│                                                                │
│  ┌─────────────────────────────────────────────────────────┐  │
│  │  Rust Backend (src-tauri/src/)                           │  │
│  │                                                          │  │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │  │
│  │  │ Focus Monitor│  │  Ollama Clnt │  │   Text I/O   │  │  │
│  │  │- Subscribe to│  │- POST /gen   │  │- Read via A11y│  │  │
│  │  │  focus events│  │- JSON parse  │  │- Write back   │  │  │
│  │  │- Detect text │  │- Diff fallbk │  │- Clipboard fb │  │  │
│  │  │  field focus │  │              │  │              │  │  │
│  │  └──────┬───────┘  └──────┬───────┘  └──────┬───────┘  │  │
│  │         │                  │                  │          │  │
│  │  ┌──────▼──────────────────▼──────────────────▼───────┐  │  │
│  │  │          Correction Orchestrator                    │  │  │
│  │  │  - Idle detection (2s debounce)                     │  │  │
│  │  │  - Request lifecycle (cancel stale, rate limit)     │  │  │
│  │  │  - History logging to SQLite                        │  │  │
│  │  └──────────────────────┬─────────────────────────────┘  │  │
│  │                         │ Tauri Events                    │  │
│  └─────────────────────────┼─────────────────────────────────┘  │
│                            │                                    │
│  ┌─────────────────────────▼─────────────────────────────────┐  │
│  │  Frontend (src/)                                           │  │
│  │  ┌────────────────┐  ┌─────────────────────────────────┐  │  │
│  │  │ Overlay Widget │  │ Dashboard Window                 │  │  │
│  │  │ (small window) │  │ - History / Analytics / Settings │  │  │
│  │  │ - Badge count  │  │                                  │  │  │
│  │  │ - Expand list  │  │                                  │  │  │
│  │  │ - Apply/Dismiss│  │                                  │  │  │
│  │  └────────────────┘  └─────────────────────────────────┘  │  │
│  └────────────────────────────────────────────────────────────┘  │
│                                                                │
│  System Tray: toggle on/off, open dashboard, status indicator  │
└────────────────────────────────────────────────────────────────┘
                            │
                       HTTP │ localhost:11434
                            ▼
                    ┌───────────────┐
                    │    Ollama     │
                    │ (user-installed)│
                    └───────────────┘
```

---

## Phase 1: Foundation & Scaffolding

### Step 1: Tauri v2 Project Init
- Initialize Tauri v2 project with Rust backend
- Configure `Cargo.toml` with:
  - `tauri` core + plugins: `tauri-plugin-global-shortcut`, `tauri-plugin-sql` (SQLite)
  - Platform deps: `uiautomation` (Windows), `accessibility` or raw CoreFoundation bindings (macOS)
  - `reqwest` + `tokio` for async HTTP
  - `serde`/`serde_json` for serialization
  - `similar` crate for diff fallback
- Configure `capabilities/` for Tauri v2 permissions (window creation, system tray, HTTP scope)
- System tray with: status icon, toggle on/off, "Open Dashboard" menu item

### Step 2: Directory Structure
```
src-tauri/
├── Cargo.toml
├── capabilities/
│   └── default.json
├── src/
│   ├── main.rs                 (App builder, setup hook, tray, command router)
│   ├── config.rs               (Settings: model, endpoint, tone, app whitelist/blacklist)
│   ├── db.rs                   (SQLite schema, history/analytics queries)
│   ├── accessibility/
│   │   ├── mod.rs              (Trait: FocusMonitor, TextReader, TextWriter)
│   │   ├── windows.rs          (#[cfg(windows)] — UIAutomation bindings)
│   │   └── macos.rs            (#[cfg(target_os = "macos")] — AXUIElement bindings)
│   ├── ai/
│   │   ├── mod.rs
│   │   ├── ollama.rs           (HTTP client, prompt construction, response parsing)
│   │   └── diff.rs             (Myers diff fallback for correction offset computation)
│   ├── orchestrator.rs         (Idle detection, request lifecycle, state machine)
│   └── overlay.rs              (Overlay window management: create, position, update, dismiss)
src/
├── index.html
├── overlay/                    (Floating widget UI — minimal HTML/CSS/JS)
│   ├── overlay.html
│   ├── overlay.css
│   └── overlay.js
└── dashboard/                  (Full dashboard UI)
    ├── dashboard.html
    ├── dashboard.css
    └── dashboard.js
```

---

## Phase 2: Accessibility Layer (Critical Path)

### Step 3: Focus Monitor — Windows (`uiautomation` crate)
- Subscribe to `UIA_AutomationFocusChangedEventId` via UIAutomation COM
- On focus change: check if the focused element supports `ValuePattern` or `TextPattern`
- If yes → mark as "active text field", start idle timer
- Store: element reference, app name, window title

### Step 4: Focus Monitor — macOS (`AXUIElement`)
- Register `AXObserver` for `kAXFocusedUIElementChangedNotification`
- On focus change: query the focused element's `AXRole` (check for `AXTextField`, `AXTextArea`)
- If text field → mark as active, start idle timer
- Requires: Accessibility permission prompt on first run

### Step 5: Text Reader/Writer
- **Read** (shared trait `TextReader`):
  - Windows: `ValuePattern::get_Value()` for full text, or `TextPattern::GetSelection()` for selected text
  - macOS: `AXValue` attribute for full text, `AXSelectedText` for selection
  - Logic: if selected text exists → use it; otherwise → full field contents
  - **Clipboard fallback**: if accessibility read fails, simulate Ctrl+A/Cmd+A → Ctrl+C/Cmd+C, read clipboard, restore original clipboard contents
- **Write** (shared trait `TextWriter`):
  - Windows: `ValuePattern::set_Value()` or `TextPattern` range replacement
  - macOS: set `AXValue` or `AXSelectedText` attribute
  - **Clipboard fallback**: write to clipboard → simulate Ctrl+V/Cmd+V → restore clipboard

---

## Phase 3: AI Pipeline

### Step 6: Ollama Client
- Async POST to `http://localhost:11434/api/generate`
- Request body: model name (from config), system prompt, user text
- System prompt requests structured JSON:
  ```
  Return ONLY a JSON array of corrections. Each item: {"offset": <char_index>, "length": <chars_to_replace>, "original": "<text>", "suggestion": "<fix>", "explanation": "<why>", "category": "grammar|clarity|tone"}
  If no corrections needed, return [].
  ```
- Stream response tokens, parse JSON when complete
- On JSON parse failure → **diff fallback**:
  - Second request with simpler prompt: "Rewrite this text with corrections only. Do not explain."
  - Compute diff between original and rewritten text using `similar` crate
  - Convert diff hunks into the same correction struct format

### Step 7: Orchestrator (State Machine)
- States per monitored field: `Idle` → `WaitingForPause` → `Checking` → `HasResults` → `Idle`
- On text field focus → enter `WaitingForPause`
- On each text change (polled every 500ms via accessibility read) → reset 2s timer
- On 2s idle → enter `Checking`, read text, send to Ollama
- On Ollama response → enter `HasResults`, emit corrections to overlay
- On text change while `Checking` → cancel in-flight request, reset timer
- On field blur → dismiss overlay, enter `Idle`
- Rate limit: max 1 in-flight Ollama request globally

---

## Phase 4: Overlay Widget

### Step 8: Floating Widget Window
- Create a Tauri overlay window (`decorations: false`, `always_on_top: true`, `skip_taskbar: true`, `focusable: false`)
- Position: near the caret position in the active text field
  - Windows: `TextPattern::GetBoundingRectangles()` or element bounding rect + estimated caret offset
  - macOS: `AXBoundsForRange` or element frame + caret index estimation
- **Badge mode** (default): small pill showing correction count + colored dot (red/blue/purple)
- **Expanded mode** (on click): scrollable list of corrections with:
  - Original text (struck through) → Suggested text
  - Category label (Grammar / Clarity / Tone)
  - Brief explanation
  - "Apply" button per correction / "Apply All" button
  - "Dismiss" to ignore a suggestion
- On "Apply": call `TextWriter` to replace text in the original field, remove correction from list
- Reposition widget on window move/resize (subscribe to window position events)

---

## Phase 5: Dashboard & Persistence

### Step 9: SQLite Schema & History
- Tables:
  - `corrections`: id, timestamp, app_name, original_text, corrected_text, category, accepted (bool)
  - `sessions`: id, start_time, end_time, app_name, total_checks, total_corrections
  - `settings`: key-value store for config
- Log every correction offered (accepted or dismissed) for analytics

### Step 10: Dashboard Window
- Opened via system tray "Open Dashboard" or a hotkey
- **History tab**: searchable/filterable list of corrections, grouped by day, filterable by app/category
- **Analytics tab**: corrections per day (line chart), category breakdown (pie chart), most-corrected patterns, acceptance rate
- **Settings tab**:
  - Ollama endpoint URL
  - Model name (dropdown populated by querying `GET /api/tags`)
  - Tone preference (formal / casual / neutral)
  - Custom system prompt override
  - Apps to monitor / ignore (whitelist/blacklist by process name)
  - Toggle: enable/disable clipboard fallback
  - Idle timeout slider (1-5 seconds)

---

## Phase 6: Polish & Hardening

### Step 11: Connection Health
- On startup: ping `GET http://localhost:11434/api/tags`
- If unreachable: tray icon changes to "offline" state, disable monitoring
- Periodic health check (every 30s), auto-resume when Ollama responds
- Surface Ollama status in dashboard

### Step 12: Edge Cases
- **Long text**: chunk into paragraphs (split on double newline), check each independently, merge results
- **Fast switching**: if user switches fields rapidly, cancel pending checks, clear stale overlays
- **Accessibility permission (macOS)**: detect if permission not granted, show a first-run dialog explaining why it's needed with a button to open System Preferences
- **Performance**: accessibility polling at 500ms is lightweight, but cap at reading max 10,000 chars per check
- **Multi-monitor**: overlay positioning must account for DPI scaling and monitor arrangement

---

## Relevant Files

- `src-tauri/Cargo.toml` — All Rust dependencies, platform-conditional deps via `[target.'cfg(...)'.dependencies]`
- `src-tauri/src/main.rs` — Tauri builder, tray setup, global shortcut, window creation for overlay + dashboard
- `src-tauri/src/accessibility/mod.rs` — Trait definitions: `FocusMonitor`, `TextReader`, `TextWriter`
- `src-tauri/src/accessibility/windows.rs` — UIAutomation: focus event subscription, ValuePattern/TextPattern read/write
- `src-tauri/src/accessibility/macos.rs` — AXUIElement: AXObserver, AXValue read/write, permission check
- `src-tauri/src/ai/ollama.rs` — reqwest client, prompt templates, JSON parsing
- `src-tauri/src/ai/diff.rs` — Myers diff using `similar` crate, conversion to correction structs
- `src-tauri/src/orchestrator.rs` — State machine, idle timer, request cancellation
- `src-tauri/src/overlay.rs` — Overlay window lifecycle, positioning logic
- `src-tauri/src/db.rs` — SQLite via rusqlite, schema migrations, query helpers
- `src-tauri/src/config.rs` — Config struct, load/save from JSON file in app data dir
- `src/overlay/` — Lightweight HTML/JS for the floating widget badge + expanded view
- `src/dashboard/` — Full dashboard: history, analytics, settings pages

---

## Verification

1. **Builds on both platforms**: `cargo build` succeeds on Windows and macOS with correct conditional compilation
2. **Tray icon**: App launches minimized to tray, icon visible, menu items work
3. **Focus detection (Windows)**: Open Notepad, focus textarea → Rust logs "text field detected: Notepad"
4. **Focus detection (macOS)**: Open TextEdit → logs "text field detected: TextEdit" (after granting permission)
5. **Text read**: Focus a text field, type text → orchestrator reads it after 2s idle (log the text)
6. **Ollama integration**: With Ollama running, type a sentence with errors → corrections returned and logged
7. **Overlay appears**: After corrections returned, floating badge appears near the text field with count
8. **Overlay expand**: Click badge → list of corrections shown with Apply/Dismiss
9. **Apply correction**: Click "Apply" → text in the original field is updated
10. **Clipboard fallback**: Test with an app where accessibility write fails → falls back to clipboard, text still gets replaced
11. **Offline handling**: Stop Ollama → tray shows offline, no crashes, no overlay spam
12. **Dashboard**: Open dashboard → history shows past corrections, analytics charts render, settings save/load
13. **Persistence**: Restart app → history and settings persist from SQLite

---

## Decisions

- **Desktop-first**: The full Tauri + accessibility API approach is Phase 1. Browser extension is Phase 2 (separate future work)
- **Always-on (soft)**: Monitors only when a text field is focused, not all focus changes. Reduces resource usage and avoids keylogger optics.
- **Tauri overlay window**: For the floating widget (simpler cross-platform, accept slight jankiness over native popups)
- **Both platforms from day one**: Windows (UIAutomation) and macOS (AXUIElement) in parallel
- **Accessibility + clipboard fallback**: Primary path is accessibility APIs; clipboard is the safety net
- **Structured JSON + diff fallback**: Try getting precise offsets from LLM, fall back to full-text diff via `similar` crate
- **Small models (3B-7B)**: Optimize prompts for fast, small models (phi3:mini, gemma2:2b)
- **Polling text changes (500ms)**: Accessibility APIs don't reliably push text-change events, so poll the focused field's value
- **No auth/multi-tenancy**: Single config file, local SQLite, no accounts
- **Manual install**: .msi (Windows) / .dmg (macOS), no MDM for now

---

## Risks & Mitigations

| Risk | Impact | Mitigation |
|------|--------|------------|
| Accessibility API coverage varies wildly per app | Some apps won't work (custom renderers, Electron apps with no a11y) | Clipboard fallback + configurable app whitelist; document supported apps |
| Small LLMs produce unreliable structured JSON | Corrections display at wrong positions | Diff fallback provides reliable offset computation |
| Caret position detection is imprecise | Overlay appears in wrong location | Fall back to element bounding rect (top-right corner) if caret position unavailable |
| macOS Accessibility permission UX is confusing | Users may not grant permission | First-run wizard with clear instructions + "Open System Preferences" button |
| Polling at 500ms may miss rapid edits | Stale text sent to LLM | 2s idle timer handles this — only checks after user stops typing |
| AV/EDR flags the app as suspicious | Enterprise deployment blocked | Sign the binary, document behavior for IT teams, consider a "what this app does" explanation in the installer |

---

## Further Considerations

1. **Electron app support**: Apps like VS Code, Slack, Discord use Electron which has partial accessibility support. UIAutomation can sometimes read from them, but write-back is unreliable. May need app-specific handling or explicit "unsupported" list.
2. **Incremental checking**: For large documents, only re-checking the changed paragraph (detect diff from last poll) would significantly reduce Ollama load. Worth adding in Phase 6 polish.
3. **Multiple text fields**: If user has multiple text fields visible (e.g., form with name + email + bio), only the focused one is monitored. Consider: should we cache results per field and re-show overlay on re-focus?

---

**Author:** Anas Semesmieh  
Engineering Manager · Solutions Architect · Homelab Enthusiast  
🌐 [anas.semesmieh.com](https://anas.semesmieh.com) · 💼 [LinkedIn](https://www.linkedin.com/in/anassemesmieh/) · 🐙 [GitHub](https://github.com/AnasSemesmieh)
