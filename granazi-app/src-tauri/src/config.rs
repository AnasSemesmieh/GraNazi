use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Ollama endpoint URL
    pub ollama_endpoint: String,
    /// Model name to use for corrections
    pub model_name: String,
    /// Tone preference
    pub tone: TonePreference,
    /// Idle timeout in milliseconds before triggering a check
    pub idle_timeout_ms: u64,
    /// Polling interval in milliseconds for text change detection
    pub poll_interval_ms: u64,
    /// Maximum characters to send per check
    pub max_chars: usize,
    /// Whether clipboard fallback is enabled
    pub clipboard_fallback: bool,
    /// Apps to ignore (by process name)
    pub ignored_apps: Vec<String>,
    /// Whether the monitor is currently enabled
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TonePreference {
    Formal,
    Casual,
    Neutral,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            ollama_endpoint: "http://localhost:11434".to_string(),
            model_name: "phi3:mini".to_string(),
            tone: TonePreference::Neutral,
            idle_timeout_ms: 2000,
            poll_interval_ms: 500,
            max_chars: 10_000,
            clipboard_fallback: true,
            ignored_apps: vec![],
            enabled: true,
        }
    }
}

impl AppConfig {
    /// Load config from the app data directory, or create default
    pub fn load() -> Self {
        let path = Self::config_path();
        match fs::read_to_string(&path) {
            Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
            Err(_) => {
                let config = Self::default();
                config.save();
                config
            }
        }
    }

    /// Save config to disk
    pub fn save(&self) {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(&path, json);
        }
    }

    /// Get the path to the config file
    fn config_path() -> PathBuf {
        let mut path = dirs_config_path();
        path.push("granazi");
        path.push("config.json");
        path
    }
}

/// Get the OS-appropriate config directory
fn dirs_config_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        std::env::var("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("C:\\Users\\Default\\AppData\\Roaming"))
    }
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
        PathBuf::from(home).join("Library").join("Application Support")
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
        PathBuf::from(home).join(".config")
    }
}
