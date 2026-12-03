use crate::protection::is_sentinel;
use serde::{Deserialize, Serialize};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TokenKind {
    Word,
    Number,
    Punctuation,
    Whitespace,
    Sentinel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Token {
    pub text: String,
    pub lower: String,
    pub start: usize,
    pub end: usize,
    pub kind: TokenKind,
}

impl Token {
    pub fn is_word(&self) -> bool {
        self.kind == TokenKind::Word
    }

    pub fn is_capitalized(&self) -> bool {
        self.text
            .chars()
            .next()
            .map(|c| c.is_uppercase())
            .unwrap_or(false)
    }

    pub fn is_all_caps(&self) -> bool {
        let mut alphas = self.text.chars().filter(|c| c.is_alphabetic()).peekable();
        let count = alphas.clone().count();
        count > 1 && alphas.all(|c| c.is_uppercase())
    }
}

/// Tokenize text into lossless tokens (words, numbers, sentinels, punctuation, whitespace)
/// so concatenating all `token.text` reproduces the exact input.
pub fn tokenize_lossless(text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut offset = 0usize;

    while offset < text.len() {
        let rest = &text[offset..];

        // Keep protection sentinels atomic.
        if rest.starts_with("⟪HPROT_") {
            if let Some(close_rel) = rest.find('⟫') {
                let len = close_rel + '⟫'.len_utf8();
                let slice = &rest[..len];
                tokens.push(Token {
                    text: slice.to_string(),
                    lower: slice.to_string(),
                    start: offset,
                    end: offset + len,
                    kind: TokenKind::Sentinel,
                });
                offset += len;
                continue;
            }
        }

        // Next chunk up to the next sentinel or end of string.
        let chunk_end = rest.find("⟪HPROT_").unwrap_or(rest.len());
        let chunk = &rest[..chunk_end];

        for (rel_idx, seg) in chunk.split_word_bound_indices() {
            let start = offset + rel_idx;
            let end = start + seg.len();
            let kind = classify_segment(seg);
            tokens.push(Token {
                text: seg.to_string(),
                lower: seg.to_lowercase(),
                start,
                end,
                kind,
            });
        }

        offset += chunk_end;
    }

    tokens
}

/// Return only word tokens (excluding whitespace, punctuation, numbers, and sentinels).
pub fn word_tokens(text: &str) -> Vec<Token> {
    tokenize_lossless(text)
        .into_iter()
        .filter(|t| t.kind == TokenKind::Word)
        .collect()
}

fn classify_segment(seg: &str) -> TokenKind {
    if is_sentinel(seg) {
        return TokenKind::Sentinel;
    }
    if seg.chars().all(|c| c.is_whitespace()) {
        return TokenKind::Whitespace;
    }
    if seg.chars().all(|c| c.is_numeric() || c == '.' || c == ',')
        && seg.chars().any(|c| c.is_numeric())
    {
        return TokenKind::Number;
    }
    if seg.chars().any(|c| c.is_alphabetic()) {
        return TokenKind::Word;
    }
    TokenKind::Punctuation
}

/// Reconstruct text from lossless tokens.
pub fn detokenize(tokens: &[Token]) -> String {
    let cap: usize = tokens.iter().map(|t| t.text.len()).sum();
    let mut out = String::with_capacity(cap);
    for t in tokens {
        out.push_str(&t.text);
    }
    out
}
