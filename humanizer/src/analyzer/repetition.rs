use crate::linguistic::sentences::{split_paragraphs, split_sentences};
use crate::linguistic::tokenizer::word_tokens;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepeatedPhrase {
    pub phrase: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepetitionReport {
    pub repeated_openings: Vec<RepeatedPhrase>,
    pub repeated_ngrams: Vec<RepeatedPhrase>,
    pub repeated_paragraph_openings: Vec<RepeatedPhrase>,
    pub duplicate_sentences: Vec<String>,
    /// 0.0 (no noticeable repetition) to 1.0 (heavy repetition).
    pub repetition_index: f64,
}

pub fn analyze_repetition(text: &str) -> RepetitionReport {
    let sentences = split_sentences(text);
    let paragraphs = split_paragraphs(text);
    let words = word_tokens(text);

    // 1. Repeated sentence openings (first 2 words, or first word if sentence has 1 word).
    let mut opening_counts: HashMap<String, usize> = HashMap::new();
    let mut exact_sentence_counts: HashMap<String, usize> = HashMap::new();

    for s in &sentences {
        let norm_sent = s.text.trim().to_ascii_lowercase();
        if norm_sent.len() > 12 {
            *exact_sentence_counts.entry(norm_sent).or_insert(0) += 1;
        }

        let toks = word_tokens(&s.text);
        if toks.is_empty() {
            continue;
        }
        let opener = if toks.len() >= 2 {
            format!("{} {}", toks[0].lower, toks[1].lower)
        } else {
            toks[0].lower.clone()
        };
        *opening_counts.entry(opener).or_insert(0) += 1;
    }

    let mut repeated_openings: Vec<RepeatedPhrase> = opening_counts
        .into_iter()
        .filter(|(_, c)| *c >= 2)
        .map(|(phrase, count)| RepeatedPhrase { phrase, count })
        .collect();
    repeated_openings.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.phrase.cmp(&b.phrase)));

    let mut duplicate_sentences: Vec<String> = exact_sentence_counts
        .into_iter()
        .filter(|(_, c)| *c >= 2)
        .map(|(s, _)| s)
        .collect();
    duplicate_sentences.sort();

    // 2. Repeated 3-grams across the whole text.
    let mut trigram_counts: HashMap<String, usize> = HashMap::new();
    if words.len() >= 3 {
        for win in words.windows(3) {
            let tri = format!("{} {} {}", win[0].lower, win[1].lower, win[2].lower);
            *trigram_counts.entry(tri).or_insert(0) += 1;
        }
    }

    let mut repeated_ngrams: Vec<RepeatedPhrase> = trigram_counts
        .into_iter()
        .filter(|(_, c)| *c >= 2)
        .map(|(phrase, count)| RepeatedPhrase { phrase, count })
        .collect();
    repeated_ngrams.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.phrase.cmp(&b.phrase)));
    repeated_ngrams.truncate(15);

    // 3. Repeated paragraph openings (structure repetition).
    let mut para_openings: HashMap<String, usize> = HashMap::new();
    for p in &paragraphs {
        let toks = word_tokens(p);
        if let Some(first) = toks.first() {
            *para_openings.entry(first.lower.clone()).or_insert(0) += 1;
        }
    }
    let mut repeated_paragraph_openings: Vec<RepeatedPhrase> = para_openings
        .into_iter()
        .filter(|(_, c)| *c >= 2)
        .map(|(phrase, count)| RepeatedPhrase { phrase, count })
        .collect();
    repeated_paragraph_openings.sort_by(|a, b| b.count.cmp(&a.count));

    // Compute normalized repetition index in [0.0, 1.0].
    let sent_denom = sentences.len().max(1) as f64;
    let opening_penalty = (repeated_openings.iter().map(|r| r.count - 1).sum::<usize>() as f64
        / sent_denom)
        .min(1.0);
    let ngram_penalty = (repeated_ngrams.len() as f64 / 10.0).min(1.0);
    let dup_penalty = if duplicate_sentences.is_empty() { 0.0 } else { 0.35 };
    let repetition_index = ((0.50 * opening_penalty + 0.30 * ngram_penalty + dup_penalty)
        .clamp(0.0, 1.0)
        * 100.0)
        .round()
        / 100.0;

    RepetitionReport {
        repeated_openings,
        repeated_ngrams,
        repeated_paragraph_openings,
        duplicate_sentences,
        repetition_index,
    }
}
