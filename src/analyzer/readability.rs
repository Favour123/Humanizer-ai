use crate::linguistic::sentences::split_sentences;
use crate::linguistic::tokenizer::word_tokens;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Readability and vocabulary complexity indicators.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadabilityMetrics {
    pub word_count: usize,
    pub sentence_count: usize,
    pub syllable_count: usize,
    pub avg_words_per_sentence: f64,
    pub avg_syllables_per_word: f64,
    pub avg_chars_per_word: f64,
    /// Flesch Reading Ease (typically 0-100; higher = easier to read).
    pub flesch_reading_ease: f64,
    /// Flesch-Kincaid Grade Level (approximate US school grade).
    pub flesch_kincaid_grade: f64,
    /// Coleman-Liau Index (character-based grade estimate).
    pub coleman_liau_index: f64,
    /// Type-Token Ratio (unique words / total words).
    pub lexical_diversity: f64,
    /// Moving-Average Type-Token Ratio over 100-word windows (length-independent lexical diversity).
    pub mattr_100: f64,
    /// Fraction of tokens that are common English function words (articles, prepositions, pronouns, auxiliaries, conjunctions).
    pub function_word_ratio: f64,
    /// Fraction of tokens with >= 8 alphabetic characters.
    pub long_word_ratio: f64,
    /// Fraction of words with >= 3 syllables.
    pub complex_word_ratio: f64,
    pub complex_words: Vec<String>,
}

pub fn compute_readability(text: &str) -> ReadabilityMetrics {
    let sentences = split_sentences(text);
    let words = word_tokens(text);

    let sentence_count = sentences.len().max(1);
    let word_count = words.len();

    if word_count == 0 {
        return ReadabilityMetrics {
            word_count: 0,
            sentence_count: 0,
            syllable_count: 0,
            avg_words_per_sentence: 0.0,
            avg_syllables_per_word: 0.0,
            avg_chars_per_word: 0.0,
            flesch_reading_ease: 100.0,
            flesch_kincaid_grade: 0.0,
            coleman_liau_index: 0.0,
            lexical_diversity: 0.0,
            mattr_100: 0.0,
            function_word_ratio: 0.0,
            long_word_ratio: 0.0,
            complex_word_ratio: 0.0,
            complex_words: Vec::new(),
        };
    }

    let mut syllable_count = 0usize;
    let mut char_count = 0usize;
    let mut unique_words = HashSet::new();
    let mut complex_set = HashSet::new();
    let mut complex_count = 0usize;
    let mut function_word_count = 0usize;
    let mut long_word_count = 0usize;

    for w in &words {
        let syl = estimate_syllables(&w.lower);
        syllable_count += syl;
        let alpha_len = w.text.chars().filter(|c| c.is_alphabetic()).count();
        char_count += alpha_len;
        unique_words.insert(w.lower.clone());
        if is_function_word(&w.lower) {
            function_word_count += 1;
        }
        if alpha_len >= 8 {
            long_word_count += 1;
        }
        if syl >= 3 && w.lower.len() >= 8 {
            complex_count += 1;
            complex_set.insert(w.lower.clone());
        }
    }

    let w_f = word_count as f64;
    let s_f = sentence_count as f64;
    let syl_f = syllable_count as f64;

    let avg_wps = w_f / s_f;
    let avg_spw = syl_f / w_f;
    let avg_cpw = char_count as f64 / w_f;

    let fre = (206.835 - 1.015 * avg_wps - 84.6 * avg_spw).clamp(0.0, 120.0);
    let fk_grade = (0.39 * avg_wps + 11.8 * avg_spw - 15.59).max(0.0);

    let l_per_100 = (char_count as f64 / w_f) * 100.0;
    let s_per_100 = (s_f / w_f) * 100.0;
    let cli = (0.0588 * l_per_100 - 0.296 * s_per_100 - 15.8).max(0.0);

    let mut complex_words: Vec<String> = complex_set.into_iter().collect();
    complex_words.sort();

    let mattr_100 = compute_mattr_100(&words);

    ReadabilityMetrics {
        word_count,
        sentence_count: sentences.len(),
        syllable_count,
        avg_words_per_sentence: round2(avg_wps),
        avg_syllables_per_word: round2(avg_spw),
        avg_chars_per_word: round2(avg_cpw),
        flesch_reading_ease: round2(fre),
        flesch_kincaid_grade: round2(fk_grade),
        coleman_liau_index: round2(cli),
        lexical_diversity: round2(unique_words.len() as f64 / w_f),
        mattr_100: round2(mattr_100),
        function_word_ratio: round2(function_word_count as f64 / w_f),
        long_word_ratio: round2(long_word_count as f64 / w_f),
        complex_word_ratio: round2(complex_count as f64 / w_f),
        complex_words,
    }
}

/// Compute length-independent Moving-Average Type-Token Ratio across 100-word windows.
fn compute_mattr_100(words: &[crate::linguistic::tokenizer::Token]) -> f64 {
    if words.is_empty() {
        return 0.0;
    }
    if words.len() < 100 {
        let uniq: HashSet<&str> = words.iter().map(|w| w.lower.as_str()).collect();
        return uniq.len() as f64 / words.len() as f64;
    }
    let mut sum = 0.0;
    let mut count = 0usize;
    let mut i = 0usize;
    while i + 100 <= words.len() {
        let uniq: HashSet<&str> = words[i..i + 100].iter().map(|w| w.lower.as_str()).collect();
        sum += uniq.len() as f64 / 100.0;
        count += 1;
        i += 25;
    }
    if count == 0 { 0.0 } else { sum / count as f64 }
}

/// Heuristic English syllable estimator.
pub fn estimate_syllables(word: &str) -> usize {
    let clean: String = word
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    if clean.is_empty() {
        return 1;
    }
    if clean.len() <= 3 {
        return 1;
    }

    let bytes = clean.as_bytes();
    let is_v = |b: u8| matches!(b, b'a' | b'e' | b'i' | b'o' | b'u' | b'y');

    let mut count = 0usize;
    let mut prev_vowel = false;
    for &b in bytes {
        let v = is_v(b);
        if v && !prev_vowel {
            count += 1;
        }
        prev_vowel = v;
    }

    if clean.ends_with('e') && !clean.ends_with("le") && count > 1 {
        count -= 1;
    }
    if clean.ends_with("ed") && !clean.ends_with("ted") && !clean.ends_with("ded") && count > 1 {
        count -= 1;
    }

    count.max(1)
}

fn is_function_word(word: &str) -> bool {
    matches!(
        word,
        "a" | "an" | "the"
            | "and" | "or" | "but" | "nor" | "so" | "yet"
            | "if" | "than" | "that" | "though" | "although" | "because" | "since" | "unless" | "until" | "when" | "where" | "whether" | "while" | "whereas"
            | "in" | "on" | "at" | "to" | "for" | "of" | "with" | "by" | "from" | "as" | "into" | "about" | "over" | "after" | "before" | "between" | "under" | "through" | "during" | "without" | "within" | "among" | "against" | "across" | "near" | "per" | "up" | "out" | "off" | "down"
            | "i" | "you" | "he" | "she" | "it" | "we" | "they" | "me" | "him" | "her" | "us" | "them"
            | "my" | "your" | "his" | "its" | "our" | "their"
            | "this" | "these" | "those" | "who" | "whom" | "whose" | "which" | "what"
            | "be" | "am" | "is" | "are" | "was" | "were" | "been" | "being"
            | "have" | "has" | "had" | "do" | "does" | "did"
            | "will" | "would" | "shall" | "should" | "can" | "could" | "may" | "might" | "must"
            | "not" | "no" | "all" | "any" | "some" | "many" | "most" | "more" | "few" | "each" | "every" | "both" | "other" | "such" | "only" | "also" | "very" | "just" | "there" | "here" | "then" | "how"
    )
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
