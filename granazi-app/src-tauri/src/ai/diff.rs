use similar::{ChangeTag, TextDiff};
use super::{Correction, CorrectionCategory};

/// Compute corrections by diffing original text against corrected text
pub fn compute_corrections(original: &str, corrected: &str) -> Vec<Correction> {
    let diff = TextDiff::from_chars(original, corrected);
    let mut corrections = Vec::new();
    let mut offset = 0;

    let changes: Vec<_> = diff.iter_all_changes().collect();
    let mut i = 0;

    while i < changes.len() {
        let change = &changes[i];
        match change.tag() {
            ChangeTag::Equal => {
                offset += change.value().len();
                i += 1;
            }
            ChangeTag::Delete => {
                // Collect consecutive deletions
                let start_offset = offset;
                let mut deleted = String::new();
                while i < changes.len() && changes[i].tag() == ChangeTag::Delete {
                    deleted.push_str(changes[i].value());
                    i += 1;
                }

                // Collect consecutive insertions (the replacement)
                let mut inserted = String::new();
                while i < changes.len() && changes[i].tag() == ChangeTag::Insert {
                    inserted.push_str(changes[i].value());
                    i += 1;
                }

                if !deleted.is_empty() {
                    corrections.push(Correction {
                        offset: start_offset,
                        length: deleted.len(),
                        original: deleted,
                        suggestion: inserted,
                        explanation: "Suggested correction".to_string(),
                        category: CorrectionCategory::Grammar, // Default; could be refined
                    });
                }

                offset = start_offset; // offset doesn't advance for deleted chars (they're being replaced)
            }
            ChangeTag::Insert => {
                // Insertion without preceding deletion
                let mut inserted = String::new();
                while i < changes.len() && changes[i].tag() == ChangeTag::Insert {
                    inserted.push_str(changes[i].value());
                    i += 1;
                }

                corrections.push(Correction {
                    offset,
                    length: 0,
                    original: String::new(),
                    suggestion: inserted,
                    explanation: "Suggested addition".to_string(),
                    category: CorrectionCategory::Clarity,
                });
            }
        }
    }

    corrections
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply_corrections(original: &str, corrections: &[Correction]) -> String {
        let mut out = original.to_string();
        let mut sorted = corrections.to_vec();
        sorted.sort_by_key(|c| c.offset);

        // Apply from end to start to keep offsets stable.
        for c in sorted.into_iter().rev() {
            let end = c.offset.saturating_add(c.length);
            if c.offset <= out.len() && end <= out.len() {
                out.replace_range(c.offset..end, &c.suggestion);
            }
        }

        out
    }

    #[test]
    fn test_simple_replacement() {
        let original = "I has a dog";
        let corrected = "I have a dog";
        let corrections = compute_corrections(original, corrected);

        assert!(!corrections.is_empty());
        assert_eq!(apply_corrections(original, &corrections), corrected);
    }

    #[test]
    fn test_no_changes() {
        let text = "This is correct.";
        let corrections = compute_corrections(text, text);
        assert!(corrections.is_empty());
    }

    #[test]
    fn test_multiple_corrections() {
        let original = "He dont like there food";
        let corrected = "He doesn't like their food";
        let corrections = compute_corrections(original, corrected);

        assert!(corrections.len() >= 2);
    }
}
