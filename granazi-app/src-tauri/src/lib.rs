mod accessibility;
mod ai;
mod config;
mod db;
mod orchestrator;

use config::AppConfig;
use db::Database;
use orchestrator::Orchestrator;
use std::sync::Arc;
use tauri::{
    image::Image,
    menu::{MenuBuilder, MenuItemBuilder},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, State,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

/// Shared application state
pub struct AppState {
    pub orchestrator: Arc<Orchestrator>,
    pub db: Arc<Database>,
    pub config: Arc<std::sync::Mutex<AppConfig>>,
}

// --- Tauri Commands ---

#[tauri::command]
async fn get_health(state: State<'_, AppState>) -> Result<bool, String> {
    let config = state.config.lock().unwrap().clone();
    let client = ai::ollama::OllamaClient::new(
        &config.ollama_endpoint,
        &config.model_name,
    );
    let result = client.health_check().await;
    log::info!("Health check for endpoint {}: {:?}", config.ollama_endpoint, result);
    result.map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_config(state: State<'_, AppState>) -> Result<AppConfig, String> {
    Ok(state.config.lock().unwrap().clone())
}

#[tauri::command]
async fn save_config(state: State<'_, AppState>, config: AppConfig) -> Result<(), String> {
    config.save();
    state.orchestrator.update_config(config.clone());
    *state.config.lock().unwrap() = config;
    Ok(())
}

#[tauri::command]
async fn get_history(state: State<'_, AppState>, limit: Option<usize>) -> Result<Vec<db::CorrectionRecord>, String> {
    state.db.get_history(limit.unwrap_or(100)).map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_analytics(state: State<'_, AppState>) -> Result<db::AnalyticsSummary, String> {
    state.db.get_analytics().map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_models(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let config = state.config.lock().unwrap().clone();
    let client = ai::ollama::OllamaClient::new(&config.ollama_endpoint, &config.model_name);
    client.list_models().await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn toggle_enabled(state: State<'_, AppState>) -> Result<bool, String> {
    let mut config = state.config.lock().unwrap().clone();
    config.enabled = !config.enabled;
    config.save();
    state.orchestrator.update_config(config.clone());
    let enabled = config.enabled;
    *state.config.lock().unwrap() = config;
    Ok(enabled)
}

#[tauri::command]
async fn check_text(state: State<'_, AppState>, text: String) -> Result<Vec<ai::Correction>, String> {
    let config = state.config.lock().unwrap().clone();
    let client = ai::ollama::OllamaClient::new(&config.ollama_endpoint, &config.model_name);
    log::info!("Checking text ({} chars) with model {}", text.len(), config.model_name);
    let result = client.check_text(&text).await.map_err(|e| e.to_string())?;
    log::info!("Got {} corrections", result.corrections.len());
    Ok(result.corrections)
}

/// A correction with its database ID for tracking acceptance
#[derive(Debug, Clone, serde::Serialize)]
struct CapturedCorrection {
    id: i64,
    offset: usize,
    length: usize,
    original: String,
    suggestion: String,
    explanation: String,
    category: ai::CorrectionCategory,
}

/// Apply a correction: hides window, copies suggestion to clipboard, pastes into original app
#[tauri::command]
async fn apply_correction(
    state: State<'_, AppState>,
    window: tauri::Window,
    id: i64,
    suggestion: String,
) -> Result<(), String> {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};

    // Mark as accepted in DB
    state.db.mark_accepted(id).map_err(|e| e.to_string())?;

    // Copy suggestion to clipboard
    let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    clipboard.set_text(&suggestion).map_err(|e| e.to_string())?;

    // Hide our window so the original app regains focus
    let _ = window.hide();

    // Wait for the original app to regain focus
    std::thread::sleep(std::time::Duration::from_millis(500));

    // Paste into the now-focused original app
    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;
    let _ = enigo.key(Key::Control, Direction::Press);
    let _ = enigo.key(Key::Unicode('v'), Direction::Click);
    let _ = enigo.key(Key::Control, Direction::Release);

    log::info!("Applied correction id={}: '{}'", id, suggestion);
    Ok(())
}

// --- App Setup ---

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize logging
    env_logger::Builder::from_default_env()
        .format_timestamp_millis()
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            // Load config
            let config = AppConfig::load();

            // Open database
            let db = Database::open().expect("Failed to open database");

            // Create orchestrator
            let orchestrator = Orchestrator::new(config.clone());

            // Store shared state
            let state = AppState {
                orchestrator: Arc::new(orchestrator),
                db: Arc::new(db),
                config: Arc::new(std::sync::Mutex::new(config)),
            };
            app.manage(state);

            // Setup system tray
            setup_tray(app.handle())?;

            // Register global hotkey: Ctrl+Shift+G to capture selected text
            let handle = app.handle().clone();
            let shortcut: Shortcut = "ctrl+shift+g".parse().expect("Invalid shortcut");
            app.global_shortcut().on_shortcut(shortcut, move |_app, _event, _shortcut| {
                let handle = handle.clone();
                tauri::async_runtime::spawn(async move {
                    capture_and_check(&handle).await;
                });
            })?;

            log::info!("GraNazi started successfully. Press Ctrl+Shift+G to check selected text.");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_health,
            get_config,
            save_config,
            get_history,
            get_analytics,
            list_models,
            toggle_enabled,
            check_text,
            apply_correction,
        ])
        .run(tauri::generate_context!())
        .expect("error while running GraNazi");
}

/// Capture selected text from any app and run grammar check
async fn capture_and_check(handle: &AppHandle) {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};
    
    log::info!("Hotkey triggered - capturing selected text");

    // Small delay to release modifier keys
    std::thread::sleep(std::time::Duration::from_millis(100));

    // Simulate Ctrl+C to copy selected text
    let mut enigo = Enigo::new(&Settings::default()).expect("Failed to init enigo");
    let _ = enigo.key(Key::Control, Direction::Press);
    let _ = enigo.key(Key::Unicode('c'), Direction::Click);
    let _ = enigo.key(Key::Control, Direction::Release);

    // Wait for clipboard to be populated
    std::thread::sleep(std::time::Duration::from_millis(200));

    // Read clipboard
    let text = match arboard::Clipboard::new().and_then(|mut cb| cb.get_text()) {
        Ok(t) if !t.trim().is_empty() => t,
        _ => {
            log::warn!("No text in clipboard after Ctrl+C");
            let _ = handle.emit("capture-error", "No text selected. Select some text and try again.");
            return;
        }
    };

    log::info!("Captured {} chars from clipboard", text.len());
    let _ = handle.emit("capture-started", &text);

    // Get config and check text
    let state = handle.state::<AppState>();
    let config = state.config.lock().unwrap().clone();
    let client = ai::ollama::OllamaClient::new(&config.ollama_endpoint, &config.model_name);

    match client.check_text(&text).await {
        Ok(result) => {
            log::info!("Got {} corrections for captured text", result.corrections.len());

            // Log each correction to DB
            let db = &state.db;
            let mut logged: Vec<CapturedCorrection> = Vec::new();
            for correction in &result.corrections {
                match db.log_correction("external", correction, false) {
                    Ok(id) => logged.push(CapturedCorrection {
                        id,
                        offset: correction.offset,
                        length: correction.length,
                        original: correction.original.clone(),
                        suggestion: correction.suggestion.clone(),
                        explanation: correction.explanation.clone(),
                        category: correction.category.clone(),
                    }),
                    Err(e) => log::error!("Failed to log correction: {}", e),
                }
            }

            let _ = handle.emit("capture-results", &logged);

            // Show the window with results
            if let Some(window) = handle.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }
        Err(e) => {
            log::error!("Failed to check captured text: {}", e);
            let _ = handle.emit("capture-error", format!("Check failed: {}", e));
        }
    }
}

fn setup_tray(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let toggle = MenuItemBuilder::with_id("toggle", "Toggle Monitoring").build(app)?;
    let dashboard = MenuItemBuilder::with_id("dashboard", "Open Dashboard").build(app)?;
    let quit = MenuItemBuilder::with_id("quit", "Quit").build(app)?;

    let menu = MenuBuilder::new(app)
        .item(&toggle)
        .item(&dashboard)
        .separator()
        .item(&quit)
        .build()?;

    let icon = Image::from_bytes(include_bytes!("../icons/32x32.png")).expect("Failed to load tray icon");
    let _tray = TrayIconBuilder::new()
        .icon(icon)
        .menu(&menu)
        .tooltip("GraNazi - Grammar Assistant")
        .on_menu_event(move |app, event| {
            match event.id().as_ref() {
                "toggle" => {
                    let state = app.state::<AppState>();
                    let mut config = state.config.lock().unwrap().clone();
                    config.enabled = !config.enabled;
                    config.save();
                    state.orchestrator.update_config(config.clone());
                    *state.config.lock().unwrap() = config;
                }
                "dashboard" => {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
                "quit" => {
                    app.exit(0);
                }
                _ => {}
            }
        })
        .build(app)?;

    Ok(())
}

