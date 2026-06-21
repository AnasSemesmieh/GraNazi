use super::{AccessibilityError, CaretPosition, FocusMonitor, TextFieldContent, TextReader, TextWriter};

/// macOS AXUIElement-based focus monitor
pub struct MacOSFocusMonitor {}

impl MacOSFocusMonitor {
    pub fn new() -> Self {
        Self {}
    }
}

impl FocusMonitor for MacOSFocusMonitor {
    fn start(&self, _on_text_field_focus: Box<dyn Fn(TextFieldContent) + Send + Sync>) -> Result<(), AccessibilityError> {
        // TODO: Register AXObserver for kAXFocusedUIElementChangedNotification
        // 1. Get system-wide accessibility element
        // 2. Create AXObserver with callback
        // 3. Add notification for focused element changed
        // 4. In callback: query AXRole, check for AXTextField/AXTextArea
        // 5. If text field, invoke callback
        log::info!("macOS focus monitor started");
        Ok(())
    }

    fn stop(&self) -> Result<(), AccessibilityError> {
        // TODO: Remove observer
        log::info!("macOS focus monitor stopped");
        Ok(())
    }

    fn has_permission(&self) -> bool {
        // TODO: Check AXIsProcessTrusted()
        false
    }
}

/// macOS AXUIElement-based text reader
pub struct MacOSTextReader {}

impl MacOSTextReader {
    pub fn new() -> Self {
        Self {}
    }
}

impl TextReader for MacOSTextReader {
    fn read_text(&self) -> Result<TextFieldContent, AccessibilityError> {
        // TODO: Implement via AXUIElement
        // 1. Get focused element: AXUIElementCopyAttributeValue(systemWide, kAXFocusedUIElementAttribute)
        // 2. Get AXValue for full text
        // 3. Get AXSelectedText for selection
        // 4. Get owning application name
        Err(AccessibilityError::NotSupported)
    }

    fn get_caret_position(&self) -> Result<CaretPosition, AccessibilityError> {
        // TODO: Use AXBoundsForRange or AXPosition + AXSize of element
        Err(AccessibilityError::NotSupported)
    }
}

/// macOS AXUIElement-based text writer
pub struct MacOSTextWriter {}

impl MacOSTextWriter {
    pub fn new() -> Self {
        Self {}
    }
}

impl TextWriter for MacOSTextWriter {
    fn write_text(&self, _text: &str) -> Result<(), AccessibilityError> {
        // TODO: Set AXValue or AXSelectedText attribute
        Err(AccessibilityError::NotSupported)
    }

    fn replace_range(&self, _offset: usize, _length: usize, _replacement: &str) -> Result<(), AccessibilityError> {
        // TODO: Use AXTextMarkerRange to select, then set AXSelectedText
        Err(AccessibilityError::NotSupported)
    }
}
