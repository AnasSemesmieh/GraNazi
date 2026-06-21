pub mod ollama;
pub mod diff;

use serde::{Deserialize, Serialize};

/// A single correction suggestion from the AI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Correction {
    /// Character offset in the original text
    pub offset: usize,
    /// Number of characters to replace
    pub length: usize,
    /// The original text segment
    pub original: String,
    /// The suggested replacement
    pub suggestion: String,
    /// Brief explanation of why
    pub explanation: String,
    /// Category of the correction
    pub category: CorrectionCategory,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum CorrectionCategory {
    Grammar,
    Clarity,
    Tone,
}

/// Result of an AI check on a text
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckResult {
    pub corrections: Vec<Correction>,
    pub original_text: String,
}
