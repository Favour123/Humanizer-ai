pub mod ai_patterns;
pub mod readability;
pub mod repetition;
pub mod sentence_structure;

use crate::analyzer::ai_patterns::{detect_patterns, PatternFinding};
use crate::analyzer::readability::{compute_readability, ReadabilityMetrics};
use crate::analyzer::repetition::{analyze_repetition, RepetitionReport};
use crate::analyzer::sentence_structure::{analyze_sentence_structure, SentenceStructureReport};
use crate::config::{HumanizerConfig, WritingContext};
use serde::{Deserialize, Serialize};

/// Complete diagnostic analysis report for a piece of text.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisReport {
    pub context: WritingContext,
    pub readability: ReadabilityMetrics,
    pub sentence_structure: SentenceStructureReport,
    pub repetition: RepetitionReport,
    pub patterns: Vec<PatternFinding>,
    pub suggestions: Vec<String>,
}

/// Analyze writing characteristics, readability, structure, repetition, and configurable patterns.
pub fn analyze_text(
    text: &str,
    context: WritingContext,
    config: &HumanizerConfig,
) -> AnalysisReport {
    let readability = compute_readability(text);
    let sentence_structure = analyze_sentence_structure(text);
    let repetition = analyze_repetition(text);
    let patterns = detect_patterns(text, context, config);
    let suggestions = build_suggestions(
        &readability,
        &sentence_structure,
        &repetition,
        &patterns,
        context,
        config,
    );

    AnalysisReport {
        context,
        readability,
        sentence_structure,
        repetition,
        patterns,
        suggestions,
    }
}

fn build_suggestions(
    readability: &ReadabilityMetrics,
    structure: &SentenceStructureReport,
    repetition: &RepetitionReport,
    patterns: &[PatternFinding],
    context: WritingContext,
    config: &HumanizerConfig,
) -> Vec<String> {
    let mut suggestions = Vec::new();
    let profile = config.effective_profile(context);

    if let Some((min_avg, max_avg)) = profile.target_avg_sentence_len {
        if readability.sentence_count >= 2 && readability.avg_words_per_sentence > max_avg {
            suggestions.push(format!(
                "Average sentence length ({:.1} words) is long for {context} writing (target {:.0}–{:.0} words); consider splitting dense sentences.",
                readability.avg_words_per_sentence, min_avg, max_avg
            ));
        }
    }

    if structure.monotonous_rhythm {
        suggestions.push(
            "Sentence lengths are very uniform (low variation). Mix shorter direct sentences with longer explanatory ones."
                .to_string(),
        );
    }

    let total_sentences = structure.sentence_lengths.len();
    if total_sentences >= 4 {
        let very_long_ratio = structure.very_long_sentences as f64 / total_sentences as f64;
        if structure.very_long_sentences >= 2 && very_long_ratio >= 0.12 {
            suggestions.push(format!(
                "{} of {} sentences ({:.0}%) run 35+ words; split dense multi-clause statements so each sentence carries one main point.",
                structure.very_long_sentences,
                total_sentences,
                very_long_ratio * 100.0
            ));
        }
    }

    if total_sentences >= 8 {
        let short_ratio = structure.short_sentences as f64 / total_sentences as f64;
        if short_ratio < 0.05 {
            suggestions.push(
                "Very few short sentences (<=10 words); mix in plain, concise factual statements to break up long prose."
                    .to_string(),
            );
        }
    }

    if readability.word_count >= 100 && readability.function_word_ratio < 0.35 {
        suggestions.push(format!(
            "Low function-word ratio ({:.0}%, typical natural English ~38%–44%) signals over-compressed, noun-heavy prose; unpack stacked modifiers and statistics into plain clauses.",
            readability.function_word_ratio * 100.0
        ));
    }

    if !repetition.repeated_openings.is_empty() {
        let top = &repetition.repeated_openings[0];
        suggestions.push(format!(
            "Sentence opening '{}' repeats {} times; vary how consecutive sentences begin.",
            top.phrase, top.count
        ));
    }

    if !repetition.duplicate_sentences.is_empty() {
        suggestions.push(format!(
            "Found {} duplicated sentence(s); remove or consolidate repeated statements.",
            repetition.duplicate_sentences.len()
        ));
    }

    if readability.complex_word_ratio > 0.22
        && !matches!(context, WritingContext::Academic | WritingContext::Research)
    {
        suggestions.push(format!(
            "High proportion of long multi-syllable words ({:.0}%); simplify non-technical phrasing where clarity improves.",
            readability.complex_word_ratio * 100.0
        ));
    }

    if readability.word_count >= 150
        && readability.mattr_100 > 0.76
        && matches!(context, WritingContext::Academic | WritingContext::Research)
    {
        suggestions.push(format!(
            "High windowed lexical diversity (MATTR-100 = {:.2}, typical authentic academic range 0.67–0.72); avoid artificially rotating synonyms when repeating core domain terms is clearer.",
            readability.mattr_100
        ));
    }

    // Deduplicate pattern-level suggestions.
    for p in patterns {
        if !suggestions.contains(&p.suggestion) {
            suggestions.push(p.suggestion.clone());
        }
    }

    if suggestions.is_empty() {
        suggestions.push(
            "No major mechanical writing patterns detected; preserve the original voice if it reads naturally."
                .to_string(),
        );
    }

    suggestions
}

impl AnalysisReport {
    pub fn to_plain_text(&self, source: &str) -> String {
        let mut out = String::new();
        out.push_str(&format!("Analysis Report: {source} (context: {})\n", self.context));
        out.push_str(&format!(
            "Words: {} | Sentences: {} | Avg sentence length: {:.1} | Flesch Reading Ease: {:.1} | FK Grade: {:.1}\n",
            self.readability.word_count,
            self.readability.sentence_count,
            self.readability.avg_words_per_sentence,
            self.readability.flesch_reading_ease,
            self.readability.flesch_kincaid_grade
        ));
        out.push_str(&format!(
            "Sentence lengths: min={} max={} std_dev={:.2} variation={:.2} (short={}, medium={}, long={}, very_long={})\n",
            self.sentence_structure.min_length,
            self.sentence_structure.max_length,
            self.sentence_structure.std_dev,
            self.sentence_structure.variation_coefficient,
            self.sentence_structure.short_sentences,
            self.sentence_structure.medium_sentences,
            self.sentence_structure.long_sentences,
            self.sentence_structure.very_long_sentences
        ));
        out.push_str(&format!(
            "Lexical diversity: {:.2} | Function words: {:.0}% | Long words (8+ chars): {:.0}% | Complex word ratio: {:.2} | Repetition index: {:.2}\n",
            self.readability.lexical_diversity,
            self.readability.function_word_ratio * 100.0,
            self.readability.long_word_ratio * 100.0,
            self.readability.complex_word_ratio,
            self.repetition.repetition_index
        ));

        if !self.patterns.is_empty() {
            out.push_str(&format!("\nDetected Patterns ({}):\n", self.patterns.len()));
            for p in &self.patterns {
                out.push_str(&format!(
                    "  - [{:?}/{:?}] \"{}\" -> {}\n",
                    p.severity, p.category, p.matched_text, p.message
                ));
            }
        } else {
            out.push_str("\nDetected Patterns: none\n");
        }

        if !self.repetition.repeated_openings.is_empty() {
            out.push_str("\nRepeated Sentence Openings:\n");
            for r in &self.repetition.repeated_openings {
                out.push_str(&format!("  - \"{}\" ({}x)\n", r.phrase, r.count));
            }
        }

        out.push_str("\nSuggested Improvements:\n");
        for s in &self.suggestions {
            out.push_str(&format!("  * {s}\n"));
        }
        out
    }

    pub fn to_markdown(&self, source: &str) -> String {
        let mut out = String::new();
        out.push_str(&format!("# Analysis Report: `{source}`\n\n"));
        out.push_str(&format!("- **Context**: `{}`\n", self.context));
        out.push_str(&format!("- **Words**: {}\n", self.readability.word_count));
        out.push_str(&format!("- **Sentences**: {}\n", self.readability.sentence_count));
        out.push_str(&format!(
            "- **Flesch Reading Ease**: {:.1} (FK Grade {:.1}, Coleman-Liau {:.1})\n",
            self.readability.flesch_reading_ease,
            self.readability.flesch_kincaid_grade,
            self.readability.coleman_liau_index
        ));
        out.push_str(&format!(
            "- **Sentence Length Distribution**: min {}, mean {:.1}, max {}, std dev {:.2}, variation {:.2} (35+ words: {})\n",
            self.sentence_structure.min_length,
            self.sentence_structure.mean_length,
            self.sentence_structure.max_length,
            self.sentence_structure.std_dev,
            self.sentence_structure.variation_coefficient,
            self.sentence_structure.very_long_sentences
        ));
        out.push_str(&format!(
            "- **Density**: function words {:.0}%, long words (8+ chars) {:.0}%, MATTR-100 {:.2}\n",
            self.readability.function_word_ratio * 100.0,
            self.readability.long_word_ratio * 100.0,
            self.readability.mattr_100
        ));
        out.push_str(&format!(
            "- **Repetition Index**: {:.2}\n\n",
            self.repetition.repetition_index
        ));

        out.push_str("## Detected Patterns\n\n");
        if self.patterns.is_empty() {
            out.push_str("No notable mechanical writing patterns detected.\n\n");
        } else {
            for p in &self.patterns {
                out.push_str(&format!(
                    "- **{:?}** (`{:?}`): `{}` — {}\n",
                    p.severity, p.category, p.matched_text, p.message
                ));
            }
            out.push('\n');
        }

        out.push_str("## Suggested Improvements\n\n");
        for s in &self.suggestions {
            out.push_str(&format!("- {s}\n"));
        }
        out
    }
}
