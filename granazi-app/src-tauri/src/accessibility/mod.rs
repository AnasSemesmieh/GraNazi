use std::fmt;

/// Represents the text content of a focused field
#[derive(Debug, Clone)]
pub struct TextFieldContent {
    /// Full text in the field
    pub full_text: String,
    /// Selected text (if any)
    pub selected_text: Option<String>,
    /// App name that owns the field
    pub app_name: String,
    /// Window title
    pub window_title: String,
}

/// Represents a position on screen for overlay placement
#[derive(Debug, Clone, Copy)]
pub struct CaretPosition {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Errors from accessibility operations
#[derive(Debug)]
pub enum AccessibilityError {
    NotSupported,
    PermissionDenied,
    NoFocusedElement,
    NotATextField,
    ReadFailed(String),
    WriteFailed(String),
}

impl fmt::Display for AccessibilityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotSupported => write!(f, "Accessibility not supported on this platform"),
            Self::PermissionDenied => write!(f, "Accessibility permission denied"),
            Self::NoFocusedElement => write!(f, "No focused element found"),
            Self::NotATextField => write!(f, "Focused element is not a text field"),
            Self::ReadFailed(msg) => write!(f, "Failed to read text: {}", msg),
            Self::WriteFailed(msg) => write!(f, "Failed to write text: {}", msg),
        }
    }
}

impl std::error::Error for AccessibilityError {}

/// Trait for monitoring focus changes and detecting text fields
pub trait FocusMonitor: Send + Sync {
    /// Start listening for focus change events.
    /// Calls the callback when a text field gains focus.
    fn start(&self, on_text_field_focus: Box<dyn Fn(TextFieldContent) + Send + Sync>) -> Result<(), AccessibilityError>;

    /// Stop listening for focus change events.
    fn stop(&self) -> Result<(), AccessibilityError>;

    /// Check if accessibility permissions are granted (macOS-specific)
    fn has_permission(&self) -> bool;
}

/// Trait for reading text from the currently focused text field
pub trait TextReader: Send + Sync {
    /// Read text from the focused field. Returns selected text if any, otherwise full text.
    fn read_text(&self) -> Result<TextFieldContent, AccessibilityError>;

    /// Get the caret/cursor position for overlay placement
    fn get_caret_position(&self) -> Result<CaretPosition, AccessibilityError>;
}

/// Trait for writing text back into the focused text field
pub trait TextWriter: Send + Sync {
    /// Replace the selected text (or full text if nothing selected) with the given string
    fn write_text(&self, text: &str) -> Result<(), AccessibilityError>;

    /// Replace a specific range (by char offset + length) with new text
    fn replace_range(&self, offset: usize, length: usize, replacement: &str) -> Result<(), AccessibilityError>;
}

#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "macos")]
pub mod macos;

/// Get the platform-specific accessibility implementation
#[cfg(target_os = "windows")]
pub fn platform_reader() -> impl TextReader {
    windows::WindowsTextReader::new()
}

#[cfg(target_os = "windows")]
pub fn platform_writer() -> impl TextWriter {
    windows::WindowsTextWriter::new()
}

#[cfg(target_os = "windows")]
pub fn platform_monitor() -> impl FocusMonitor {
    windows::WindowsFocusMonitor::new()
}

#[cfg(target_os = "macos")]
pub fn platform_reader() -> impl TextReader {
    macos::MacOSTextReader::new()
}

#[cfg(target_os = "macos")]
pub fn platform_writer() -> impl TextWriter {
    macos::MacOSTextWriter::new()
}

#[cfg(target_os = "macos")]
pub fn platform_monitor() -> impl FocusMonitor {
    macos::MacOSFocusMonitor::new()
}
