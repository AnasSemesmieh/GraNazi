use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use crate::ai::{CheckResult, ollama::OllamaClient};
use crate::config::AppConfig;

/// The orchestrator state machine for a monitored text field
#[derive(Debug, Clone, PartialEq)]
pub enum OrchestratorState {
    /// No text field focused
    Idle,
    /// Text field focused, waiting for typing pause
    WaitingForPause,
    /// Idle timeout reached, sending to Ollama
    Checking,
    /// Corrections available for display
    HasResults,
}

/// Events that drive the orchestrator state machine
#[derive(Debug)]
pub enum OrchestratorEvent {
    /// A text field gained focus
    TextFieldFocused { app_name: String },
    /// Text changed in the focused field
    TextChanged { text: String },
    /// The idle timer fired (user stopped typing)
    IdleTimeout { text: String },
    /// Ollama returned corrections
    CheckComplete(CheckResult),
    /// The text field lost focus
    FieldBlurred,
    /// User applied a correction
    CorrectionApplied { index: usize },
    /// User dismissed a correction
    CorrectionDismissed { index: usize },
    /// Cancel any in-flight check
    Cancel,
}

/// Messages from the orchestrator to the UI layer
#[derive(Debug, Clone, serde::Serialize)]
#[serde(tag = "type")]
pub enum OrchestratorMessage {
    /// Show the overlay with corrections
    ShowOverlay { corrections: Vec<crate::ai::Correction> },
    /// Hide the overlay
    HideOverlay,
    /// Update Ollama connection status
    ConnectionStatus { online: bool },
    /// State changed
    StateChanged { state: String },
}

/// The orchestrator manages the check lifecycle
pub struct Orchestrator {
    state: Arc<Mutex<OrchestratorState>>,
    config: Arc<Mutex<AppConfig>>,
    ollama: Arc<OllamaClient>,
    last_text: Arc<Mutex<String>>,
    last_change: Arc<Mutex<Instant>>,
    current_app: Arc<Mutex<String>>,
}

impl Orchestrator {
    pub fn new(config: AppConfig) -> Self {
        let ollama = OllamaClient::new(&config.ollama_endpoint, &config.model_name);
        Self {
            state: Arc::new(Mutex::new(OrchestratorState::Idle)),
            config: Arc::new(Mutex::new(config)),
            ollama: Arc::new(ollama),
            last_text: Arc::new(Mutex::new(String::new())),
            last_change: Arc::new(Mutex::new(Instant::now())),
            current_app: Arc::new(Mutex::new(String::new())),
        }
    }

    /// Get current state
    pub fn state(&self) -> OrchestratorState {
        self.state.lock().unwrap().clone()
    }

    /// Process an event and return messages for the UI
    pub async fn handle_event(&self, event: OrchestratorEvent) -> Vec<OrchestratorMessage> {
        let mut messages = Vec::new();

        match event {
            OrchestratorEvent::TextFieldFocused { app_name } => {
                *self.state.lock().unwrap() = OrchestratorState::WaitingForPause;
                *self.current_app.lock().unwrap() = app_name;
                *self.last_change.lock().unwrap() = Instant::now();
                messages.push(OrchestratorMessage::StateChanged { state: "waiting".to_string() });
            }

            OrchestratorEvent::TextChanged { text } => {
                *self.last_text.lock().unwrap() = text;
                *self.last_change.lock().unwrap() = Instant::now();
                *self.state.lock().unwrap() = OrchestratorState::WaitingForPause;
            }

            OrchestratorEvent::IdleTimeout { text } => {
                let config = self.config.lock().unwrap().clone();
                if !config.enabled || text.is_empty() {
                    return messages;
                }

                // Truncate if too long
                let text_to_check = if text.len() > config.max_chars {
                    text[..config.max_chars].to_string()
                } else {
                    text
                };

                *self.state.lock().unwrap() = OrchestratorState::Checking;
                messages.push(OrchestratorMessage::StateChanged { state: "checking".to_string() });

                // Perform the check
                match self.ollama.check_text(&text_to_check).await {
                    Ok(result) => {
                        if result.corrections.is_empty() {
                            *self.state.lock().unwrap() = OrchestratorState::Idle;
                            messages.push(OrchestratorMessage::HideOverlay);
                        } else {
                            *self.state.lock().unwrap() = OrchestratorState::HasResults;
                            messages.push(OrchestratorMessage::ShowOverlay {
                                corrections: result.corrections,
                            });
                        }
                    }
                    Err(e) => {
                        log::error!("Ollama check failed: {}", e);
                        *self.state.lock().unwrap() = OrchestratorState::Idle;
                        messages.push(OrchestratorMessage::ConnectionStatus { online: false });
                    }
                }
            }

            OrchestratorEvent::FieldBlurred => {
                *self.state.lock().unwrap() = OrchestratorState::Idle;
                messages.push(OrchestratorMessage::HideOverlay);
                messages.push(OrchestratorMessage::StateChanged { state: "idle".to_string() });
            }

            OrchestratorEvent::Cancel => {
                *self.state.lock().unwrap() = OrchestratorState::WaitingForPause;
                messages.push(OrchestratorMessage::HideOverlay);
            }

            _ => {}
        }

        messages
    }

    /// Update the config (e.g., from settings UI)
    pub fn update_config(&self, config: AppConfig) {
        *self.config.lock().unwrap() = config;
    }

    /// Check if idle timeout has been reached
    pub fn check_idle_timeout(&self) -> Option<String> {
        let config = self.config.lock().unwrap();
        let last_change = *self.last_change.lock().unwrap();
        let state = self.state.lock().unwrap().clone();

        if state == OrchestratorState::WaitingForPause
            && last_change.elapsed() >= Duration::from_millis(config.idle_timeout_ms)
        {
            Some(self.last_text.lock().unwrap().clone())
        } else {
            None
        }
    }
}
