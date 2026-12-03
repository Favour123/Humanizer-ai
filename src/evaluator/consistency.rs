use crate::analyzer::ai_patterns::{PatternCategory, PatternFinding};
use crate::analyzer::repetition::RepetitionReport;
use crate::analyzer::sentence_structure::SentenceStructureReport;
use crate::linguistic::sentences::split_paragraphs;

/// Compute structural consistency, sentence variety, repetition, and transition balance scores (0..=100).
pub fn score_structure_and_consistency(
    text: &str,
    structure: &SentenceStructureReport,
    repetition: &RepetitionReport,
    patterns: &[PatternFinding],
) -> (f64, f64, f64, f64) {
    // 1. Repetition score (100 = no mechanical repetition).
    let repetition_score = ((1.0 - repetition.repetition_index) * 100.0).clamp(0.0, 100.0);

    // 2. Sentence variety score calibrated against empirical human academic prose (CV ~0.50–0.60).
    let sentence_variety_score = if structure.sentence_lengths.len() < 3 {
        85.0
    } else {
        let cv = structure.variation_coefficient;
        if (0.42..=0.85).contains(&cv) && structure.max_uniform_streak < 4 {
            96.0
        } else if cv >= 0.30 && structure.max_uniform_streak < 4 {
            86.0
        } else if cv >= 0.22 {
            72.0
        } else {
            (48.0 + cv * 100.0).clamp(30.0, 70.0)
        }
    };

    // 3. Transition balance score.
    let transition_issues = patterns
        .iter()
        .filter(|p| p.category == PatternCategory::ExcessiveTransitions)
        .count();
    let transition_balance_score = (100.0 - (transition_issues as f64 * 25.0)).clamp(25.0, 100.0);

    // 4. Structural consistency across paragraphs.
    let paragraphs = split_paragraphs(text);
    let repeated_para_openings = repetition.repeated_paragraph_openings.len();
    let structural_consistency_score = if paragraphs.len() <= 1 {
        90.0
    } else {
        let penalty = (repeated_para_openings as f64 * 12.0).min(40.0);
        (95.0 - penalty).clamp(40.0, 100.0)
    };

    (
        round1(repetition_score),
        round1(sentence_variety_score),
        round1(transition_balance_score),
        round1(structural_consistency_score),
    )
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
