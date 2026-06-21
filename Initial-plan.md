You are an expert systems engineer specializing in low-level cross-platform desktop applications, OS accessibility framework integrations, and local AI workflows using **Tauri** and **Rust**.

### Objective
We are building a local-first, privacy-compliant, cross-platform alternative to Grammarly that runs entirely in the background on both Windows and macOS using the Tauri framework. The tool must sit in the system tray, register global hotkeys, read text directly from the focused text field using native OS Accessibility APIs in Rust (without touching the system clipboard), pipe the text to a local Ollama instance for a grammar/tone wash, and inline-substitute the changes.

### Tech Stack Strategy
We will use a **Tauri (v2)** architecture consisting of a lightweight web frontend and an asynchronous Rust backend core.
- **Tauri Layer:** Handles the application lifecycle, system tray configuration, global hotkey registration (`tauri-plugin-global-shortcut`), and any future overlay windows or settings dashboards.
- **Rust Backend Core (src-tauri):** 
  - **Windows:** Use the `uiautomation` crate to bind directly to the Microsoft UI Automation framework (`ValuePattern` and `TextPattern`).
  - **macOS:** Use the `axuielement` crate to interface safely with Apple's ApplicationServices framework (`AXUIElement`).
- **Inference Pipeline:** Rust `reqwest` (via Tokio) running in a Tauri command context targeting a local Ollama endpoint (`http://localhost:11434`).

### Project Scaffolding & Directory Structure
The architecture must follow a clean Tauri project template:
├── src/ (Frontend - HTML/TS/JS for Settings/Overlay UI)
└── src-tauri/ (Backend - Native Rust core)
    ├── Cargo.toml (Configured with Tauri dependencies and target-specific OS bindings)
    ├── capabilities/ (Tauri v2 security permissions)
    └── src/
        ├── main.rs (Tauri application builder, setup hook, and command router)
        ├── config.rs (Ollama endpoints, model selection constants, system prompts)
        ├── core/
        │   ├── mod.rs (Accessibility abstraction traits)
        │   ├── windows.rs (Conditional compile: #[cfg(target_os = "windows")])
        │   └── macos.rs (Conditional compile: #[cfg(target_os = "macos")])
        └── ai/
            ├── mod.rs
            └── ollama.rs (Async reqwest handler for the LLM)

### Architectural Implementation Plan
We must build this project incrementally. Do not generate the entire codebase at once. Let's tackle this step-by-step, starting with foundational scaffolding.

#### Step 1: Tauri Project Initialization & Scaffolding
- Setup a complete `Cargo.toml` file located in `src-tauri/` specifying required Tauri core libraries, plugins (`tauri-plugin-global-shortcut`), and platform-specific dependencies (`uiautomation` for Windows, `axuielement` and `core-foundation` for macOS).
- Write a clean `src-tauri/src/main.rs` that sets up a basic Tauri application instance, configures a system tray icon, and registers a dummy global shortcut handler shell.

#### Step 2: The Core Accessibility Text-Reader (Rust)
- Implement the native text-reading functions for both target platforms under their respective `#[cfg]` gates in `core/windows.rs` and `core/macos.rs`.
- The functions must query the OS for the current *focused UI element* and attempt to safely extract the currently highlighted/selected text layout without touching the system clipboard.
- Expose this functionality to Tauri via a custom `#[tauri::command]` so it can be cleanly triggered by hotkeys or frontend interface events.

#### Step 3: Global Hotkey Plumbing & Ollama Structuring
- Wire the real accessibility text-reader into the active `tauri-plugin-global-shortcut` event handler loop. 
- When the hotkey is triggered, pass the captured text into an asynchronous Rust function that leverages `reqwest` to format a structured, non-conversational POST request to the local Ollama daemon.

#### Step 4: Text Substitution & Injection
- Complete the execution cycle. Once the local model yields the clean text result, write it directly back into the targeted input field using native OS accessibility setter patterns.

---

### Instructions for Your First Turn:
1. Acknowledge this hybrid Tauri + Rust architecture.
2. Generate the complete `src-tauri/Cargo.toml` configuration, including target-specific dependency branching blocks.
3. Write the base code for **Step 1** (The main Tauri application loop in `src-tauri/src/main.rs` with the system tray configuration and the basic global hotkey plugin wiring) and pause execution so we can verify the workspace compiles properly.

---

**Author:** Anas Semesmieh  
Engineering Manager · Solutions Architect · Homelab Enthusiast  
🌐 [anas.semesmieh.com](https://anas.semesmieh.com) · 💼 [LinkedIn](https://www.linkedin.com/in/anassemesmieh/) · 🐙 [GitHub](https://github.com/AnasSemesmieh)