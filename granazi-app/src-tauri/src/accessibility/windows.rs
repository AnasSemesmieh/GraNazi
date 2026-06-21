use super::{AccessibilityError, CaretPosition, FocusMonitor, TextFieldContent, TextReader, TextWriter};

/// Windows UIAutomation-based focus monitor
pub struct WindowsFocusMonitor;

impl WindowsFocusMonitor {
    pub fn new() -> Self {
        Self
    }
}

impl FocusMonitor for WindowsFocusMonitor {
    fn start(&self, _on_text_field_focus: Box<dyn Fn(TextFieldContent) + Send + Sync>) -> Result<(), AccessibilityError> {
        // Focus monitoring with event handlers is complex in UIAutomation
        // For now, we'll rely on the polling approach in the orchestrator
        log::info!("Windows focus monitor started (polling mode)");
        Ok(())
    }

    fn stop(&self) -> Result<(), AccessibilityError> {
        log::info!("Windows focus monitor stopped");
        Ok(())
    }

    fn has_permission(&self) -> bool {
        // Windows doesn't require explicit accessibility permission
        true
    }
}

/// Windows UIAutomation-based text reader
/// Note: Full UIAutomation support requires COM initialization
/// For MVP, we rely on clipboard fallback (configured in app config)
pub struct WindowsTextReader;

impl WindowsTextReader {
    pub fn new() -> Self {
        Self
    }
}

impl TextReader for WindowsTextReader {
    fn read_text(&self) -> Result<TextFieldContent, AccessibilityError> {
        // UIAutomation support requires complex COM initialization
        // The app config has clipboard_fallback: true for MVP
        log::debug!("UIAutomation TextReader stub - using clipboard fallback approach");
        Err(AccessibilityError::NotSupported)
    }

    fn get_caret_position(&self) -> Result<CaretPosition, AccessibilityError> {
        // Will implement in next phase using GetCaretPos Windows API
        Ok(CaretPosition {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        })
    }
}

/// Windows UIAutomation-based text writer
/// Note: Text input on Windows can use SendInput API or clipboard + Ctrl+V
pub struct WindowsTextWriter;

impl WindowsTextWriter {
    pub fn new() -> Self {
        Self
    }
}

impl TextWriter for WindowsTextWriter {
    fn write_text(&self, _text: &str) -> Result<(), AccessibilityError> {
        // Text writing will use keyboard simulation or clipboard + paste
        // Implementation in next phase
        log::debug!("TextWriter not yet fully implemented on Windows");
        Err(AccessibilityError::NotSupported)
    }

    fn replace_range(&self, _offset: usize, _length: usize, _replacement: &str) -> Result<(), AccessibilityError> {
        // Will use keyboard selection + typing or clipboard operations
        // Implementation in next phase
        log::debug!("TextWriter range replacement not yet implemented");
        Err(AccessibilityError::NotSupported)
    }
}
