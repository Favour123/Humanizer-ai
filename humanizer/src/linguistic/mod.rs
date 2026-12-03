pub mod contractions;
pub mod embeddings;
pub mod morphology;
pub mod pos;
pub mod sentences;
pub mod synonyms;
pub mod tokenizer;

use unicode_normalization::UnicodeNormalization;

/// Normalize input text to Unicode NFC form while preserving newlines and formatting.
pub fn normalize_unicode(text: &str) -> String {
    text.nfc().collect()
}

/// Apply the capitalization shape of `source` onto `replacement`.
pub fn match_case(source: &str, replacement: &str) -> String {
    if source.is_empty() || replacement.is_empty() {
        return replacement.to_string();
    }

    let alpha_chars: Vec<char> = source.chars().filter(|c| c.is_alphabetic()).collect();
    if alpha_chars.is_empty() {
        return replacement.to_string();
    }

    if alpha_chars.len() > 1 && alpha_chars.iter().all(|c| c.is_uppercase()) {
        return replacement.to_uppercase();
    }

    let first_alpha_upper = alpha_chars[0].is_uppercase();
    if first_alpha_upper {
        let mut chars = replacement.chars();
        if let Some(first) = chars.next() {
            let mut out = String::with_capacity(replacement.len());
            for up in first.to_uppercase() {
                out.push(up);
            }
            out.push_str(chars.as_str());
            return out;
        }
    }

    replacement.to_string()
}
