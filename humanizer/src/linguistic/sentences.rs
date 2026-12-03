use serde::{Deserialize, Serialize};
use unicode_segmentation::UnicodeSegmentation;

/// A single sentence slice with byte offsets into its source text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SentenceSpan {
    pub text: String,
    pub start: usize,
    pub end: usize,
    pub paragraph_index: usize,
}

const ABBREVIATIONS: &[&str] = &[
    "mr", "mrs", "ms", "dr", "prof", "sr", "jr", "st", "vs", "etc", "fig", "figs", "eq", "eqs",
    "sec", "ch", "vol", "no", "pp", "p", "al", "inc", "ltd", "corp", "dept", "univ", "est",
    "approx", "jan", "feb", "mar", "apr", "jun", "jul", "aug", "sep", "sept", "oct", "nov",
    "dec", "e.g", "i.e", "u.s", "u.k", "ph.d", "m.d", "b.s", "m.s", "a.m", "p.m",
];

/// Split text into paragraphs (separated by one or more blank lines).
pub fn split_paragraphs(text: &str) -> Vec<&str> {
    let mut paragraphs = Vec::new();
    let mut start = 0usize;
    let bytes = text.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] == b'\n' {
            let mut j = i + 1;
            while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t' || bytes[j] == b'\r') {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'\n' {
                let slice = text[start..i].trim();
                if !slice.is_empty() {
                    paragraphs.push(slice);
                }
                while j < bytes.len()
                    && (bytes[j] == b'\n' || bytes[j] == b'\r' || bytes[j] == b' ' || bytes[j] == b'\t')
                {
                    j += 1;
                }
                start = j;
                i = j;
                continue;
            }
        }
        i += 1;
    }

    let tail = text[start..].trim();
    if !tail.is_empty() {
        paragraphs.push(tail);
    }

    paragraphs
}

/// Segment text into sentences while respecting abbreviations, decimals, citations, and Markdown headings/lists.
pub fn split_sentences(text: &str) -> Vec<SentenceSpan> {
    let mut sentences = Vec::new();
    let paragraphs = split_paragraphs(text);

    let mut search_base = 0usize;
    for (p_idx, para) in paragraphs.into_iter().enumerate() {
        let para_offset = text[search_base..]
            .find(para)
            .map(|rel| search_base + rel)
            .unwrap_or(search_base);
        search_base = para_offset + para.len();

        let para_sentences = split_paragraph_sentences(para);
        let mut inner_cursor = 0usize;
        for s in para_sentences {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                continue;
            }
            let rel = para[inner_cursor..].find(trimmed).unwrap_or(0);
            let start = para_offset + inner_cursor + rel;
            let end = start + trimmed.len();
            inner_cursor += rel + trimmed.len();

            sentences.push(SentenceSpan {
                text: trimmed.to_string(),
                start,
                end,
                paragraph_index: p_idx,
            });
        }
    }

    sentences
}

/// Split a single paragraph into sentence strings with abbreviation awareness.
pub fn split_paragraph_sentences(paragraph: &str) -> Vec<String> {
    let trimmed = paragraph.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    // Preserve standalone Markdown headings or fenced blocks as single units.
    if trimmed.starts_with('#') || trimmed.starts_with("```") || trimmed.starts_with("~~~") {
        return vec![trimmed.to_string()];
    }

    let raw_segments: Vec<&str> = trimmed.unicode_sentences().collect();
    if raw_segments.len() <= 1 {
        return vec![trimmed.to_string()];
    }

    let mut merged: Vec<String> = Vec::with_capacity(raw_segments.len());
    for seg in raw_segments {
        let seg_trim = seg.trim();
        if seg_trim.is_empty() {
            continue;
        }
        if let Some(prev) = merged.last_mut() {
            if ends_with_abbreviation(prev) || should_merge_continuation(prev, seg_trim) {
                prev.push(' ');
                prev.push_str(seg_trim);
                continue;
            }
        }
        merged.push(seg_trim.to_string());
    }

    merged
}

fn ends_with_abbreviation(s: &str) -> bool {
    let trimmed = s.trim_end();
    if !trimmed.ends_with('.') {
        return false;
    }

    let without_dot = &trimmed[..trimmed.len() - 1];
    let last_token = without_dot
        .split(|c: char| c.is_whitespace() || c == '(' || c == '[' || c == '"' || c == '“')
        .next_back()
        .unwrap_or("");

    if last_token.is_empty() {
        return false;
    }

    let lower = last_token.to_ascii_lowercase();
    if ABBREVIATIONS.contains(&lower.as_str()) {
        return true;
    }

    // Single capital letter initial (e.g., "J." in "J. Smith").
    if last_token.len() == 1 && last_token.chars().all(|c| c.is_ascii_uppercase()) {
        return true;
    }

    // Multi-period initialism like "U.S." or "Ph.D."
    if last_token.contains('.')
        && last_token
            .chars()
            .all(|c| c.is_ascii_alphabetic() || c == '.')
    {
        return true;
    }

    false
}

fn should_merge_continuation(prev: &str, next: &str) -> bool {
    // Do not split if next segment starts with a lowercase letter after an abbreviation or ellipsis.
    if prev.ends_with("...") || prev.ends_with('…') {
        if let Some(first) = next.chars().next() {
            if first.is_lowercase() {
                return true;
            }
        }
    }

    // Do not split inside unclosed parentheses (e.g. citations like "(Smith et al., 2020)").
    let open_parens = prev.matches('(').count();
    let close_parens = prev.matches(')').count();
    if open_parens > close_parens {
        return true;
    }

    false
}

/// Count words in a sentence or text slice using Unicode word boundaries, ignoring pure punctuation.
pub fn count_words(text: &str) -> usize {
    text.unicode_words().count()
}
