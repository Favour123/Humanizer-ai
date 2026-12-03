use crate::linguistic::sentences::{count_words, split_sentences};
use serde::{Deserialize, Serialize};

/// Statistical distribution of sentence lengths and rhythm variety.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SentenceStructureReport {
    pub sentence_lengths: Vec<usize>,
    pub min_length: usize,
    pub max_length: usize,
    pub mean_length: f64,
    pub std_dev: f64,
    /// Coefficient of variation (`std_dev / mean_length`): higher indicates more varied rhythm.
    pub variation_coefficient: f64,
    pub short_sentences: usize,     // <= 10 words
    pub medium_sentences: usize,    // 11..=22 words
    pub long_sentences: usize,      // >= 23 words
    pub very_long_sentences: usize, // >= 35 words
    /// Longest run of consecutive sentences whose lengths stay within ±4 words of each other.
    pub max_uniform_streak: usize,
    pub monotonous_rhythm: bool,
}

pub fn analyze_sentence_structure(text: &str) -> SentenceStructureReport {
    let sentences = split_sentences(text);
    let lengths: Vec<usize> = sentences
        .iter()
        .map(|s| count_words(&s.text))
        .filter(|&n| n > 0)
        .collect();

    if lengths.is_empty() {
        return SentenceStructureReport {
            sentence_lengths: Vec::new(),
            min_length: 0,
            max_length: 0,
            mean_length: 0.0,
            std_dev: 0.0,
            variation_coefficient: 0.0,
            short_sentences: 0,
            medium_sentences: 0,
            long_sentences: 0,
            very_long_sentences: 0,
            max_uniform_streak: 0,
            monotonous_rhythm: false,
        };
    }

    let min_length = *lengths.iter().min().unwrap_or(&0);
    let max_length = *lengths.iter().max().unwrap_or(&0);
    let sum: usize = lengths.iter().sum();
    let mean = sum as f64 / lengths.len() as f64;

    let variance = lengths
        .iter()
        .map(|&l| {
            let d = l as f64 - mean;
            d * d
        })
        .sum::<f64>()
        / lengths.len() as f64;
    let std_dev = variance.sqrt();
    let cv = if mean > 0.0 { std_dev / mean } else { 0.0 };

    let mut short = 0usize;
    let mut medium = 0usize;
    let mut long = 0usize;
    let mut very_long = 0usize;
    for &l in &lengths {
        if l <= 10 {
            short += 1;
        } else if l <= 22 {
            medium += 1;
        } else {
            long += 1;
            if l >= 35 {
                very_long += 1;
            }
        }
    }

    // Detect consecutive uniform-length streaks (e.g., 4+ medium sentences in a row within ±4 words).
    let mut max_uniform_streak = 1usize;
    let mut current_streak = 1usize;
    for win in lengths.windows(2) {
        if win[0].abs_diff(win[1]) <= 4 {
            current_streak += 1;
            max_uniform_streak = max_uniform_streak.max(current_streak);
        } else {
            current_streak = 1;
        }
    }

    let monotonous_rhythm = (lengths.len() >= 4 && cv < 0.25) || max_uniform_streak >= 4;

    SentenceStructureReport {
        sentence_lengths: lengths,
        min_length,
        max_length,
        mean_length: round2(mean),
        std_dev: round2(std_dev),
        variation_coefficient: round2(cv),
        short_sentences: short,
        medium_sentences: medium,
        long_sentences: long,
        very_long_sentences: very_long,
        max_uniform_streak,
        monotonous_rhythm,
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
