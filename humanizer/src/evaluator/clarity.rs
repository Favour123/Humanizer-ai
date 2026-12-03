use crate::analyzer::readability::ReadabilityMetrics;
use crate::config::{HumanizerConfig, WritingContext};

/// Compute clarity and readability scores (0..=100) tailored to the target writing context.
pub fn score_clarity_and_readability(
    metrics: &ReadabilityMetrics,
    context: WritingContext,
    config: &HumanizerConfig,
) -> (f64, f64, f64) {
    if metrics.word_count == 0 {
        return (100.0, 100.0, 100.0);
    }

    let profile = config.effective_profile(context);
    let (target_min_len, target_max_len) = profile.target_avg_sentence_len.unwrap_or((11.0, 22.0));

    // Readability score adjusted for context expectations (academic prose naturally has lower Flesch score).
    let target_fre = match context {
        WritingContext::Academic | WritingContext::Research => 40.0,
        WritingContext::TechnicalDocs => 50.0,
        WritingContext::Professional | WritingContext::Business | WritingContext::JobApplication => {
            58.0
        }
        _ => 65.0,
    };

    let fre_delta = (target_fre - metrics.flesch_reading_ease).max(0.0);
    let readability_score = (100.0 - fre_delta * 1.1).clamp(20.0, 100.0);

    // Clarity score penalizes overly long sentences and excessive non-academic multi-syllable density.
    let len_penalty = if metrics.avg_words_per_sentence > target_max_len {
        ((metrics.avg_words_per_sentence - target_max_len) * 2.5).min(35.0)
    } else if metrics.sentence_count >= 3 && metrics.avg_words_per_sentence < target_min_len * 0.5 {
        10.0
    } else {
        0.0
    };

    let max_complex = match context {
        WritingContext::Academic | WritingContext::Research => 0.30,
        WritingContext::TechnicalDocs => 0.25,
        _ => 0.18,
    };
    let vocab_excess = (metrics.complex_word_ratio - max_complex).max(0.0);
    let vocab_balance_score = (100.0 - vocab_excess * 180.0).clamp(25.0, 100.0);

    let clarity_score = (100.0 - len_penalty - vocab_excess * 120.0).clamp(20.0, 100.0);

    (
        round1(clarity_score),
        round1(readability_score),
        round1(vocab_balance_score),
    )
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
