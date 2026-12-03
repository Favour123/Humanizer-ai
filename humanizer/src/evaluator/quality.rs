use crate::analyzer::ai_patterns::{PatternFinding, Severity};
use crate::analyzer::AnalysisReport;
use crate::config::{HumanizerConfig, WritingContext};
use crate::evaluator::clarity::score_clarity_and_readability;
use crate::evaluator::consistency::score_structure_and_consistency;
use crate::linguistic::embeddings::{EmbeddingProvider, LexicalSimilarityProvider};
use crate::protection::{verify_semantic_preservation, SemanticInvariantReport};
use serde::{Deserialize, Serialize};

pub const WRITING_CHARACTERISTIC_DISCLAIMER: &str =
    "These metrics evaluate measurable writing characteristics (clarity, readability, repetition, \
     sentence variety, and pattern density). They are NOT a scientifically validated authorship \
     or AI-versus-human probability detector.";

/// Structured writing-quality evaluation report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityReport {
    pub context: WritingContext,
    pub clarity_score: f64,
    pub readability_score: f64,
    pub naturalness_indicator: f64,
    pub repetition_score: f64,
    pub sentence_variety_score: f64,
    pub vocabulary_balance_score: f64,
    pub transition_balance_score: f64,
    pub structural_consistency_score: f64,
    pub semantic_similarity_to_original: Option<f64>,
    pub semantic_preservation: SemanticInvariantReport,
    pub overall_writing_quality: f64,
    pub pattern_count: usize,
    pub recommendations: Vec<String>,
    pub disclaimer: String,
}

pub fn build_quality_report(
    text: &str,
    original: Option<&str>,
    analysis: &AnalysisReport,
    context: WritingContext,
    config: &HumanizerConfig,
) -> QualityReport {
    let (clarity_score, readability_score, vocabulary_balance_score) =
        score_clarity_and_readability(&analysis.readability, context, config);

    let (
        repetition_score,
        sentence_variety_score,
        transition_balance_score,
        structural_consistency_score,
    ) = score_structure_and_consistency(
        text,
        &analysis.sentence_structure,
        &analysis.repetition,
        &analysis.patterns,
    );

    let pattern_penalty = compute_pattern_penalty(&analysis.patterns);
    let naturalness_indicator = round1(
        (0.45 * (100.0 - pattern_penalty)
            + 0.25 * sentence_variety_score
            + 0.20 * repetition_score
            + 0.10 * transition_balance_score)
            .clamp(0.0, 100.0),
    );

    let baseline = original.unwrap_or(text);
    let semantic_preservation = verify_semantic_preservation(baseline, text, config);

    let semantic_similarity_to_original = original.map(|orig| {
        let provider = LexicalSimilarityProvider::new();
        let sim = provider.similarity(orig, text).unwrap_or(1.0);
        (sim * 1000.0).round() / 1000.0
    });

    let overall_writing_quality = round1(
        (0.20 * clarity_score
            + 0.15 * readability_score
            + 0.20 * naturalness_indicator
            + 0.12 * repetition_score
            + 0.11 * sentence_variety_score
            + 0.08 * vocabulary_balance_score
            + 0.07 * transition_balance_score
            + 0.07 * structural_consistency_score)
            .clamp(0.0, 100.0),
    );

    let mut recommendations = analysis.suggestions.clone();
    if !semantic_preservation.passed {
        for v in &semantic_preservation.violations {
            recommendations.push(format!("Semantic preservation warning: {v}"));
        }
    }

    QualityReport {
        context,
        clarity_score,
        readability_score,
        naturalness_indicator,
        repetition_score,
        sentence_variety_score,
        vocabulary_balance_score,
        transition_balance_score,
        structural_consistency_score,
        semantic_similarity_to_original,
        semantic_preservation,
        overall_writing_quality,
        pattern_count: analysis.patterns.len(),
        recommendations,
        disclaimer: WRITING_CHARACTERISTIC_DISCLAIMER.to_string(),
    }
}

fn compute_pattern_penalty(patterns: &[PatternFinding]) -> f64 {
    let raw: f64 = patterns
        .iter()
        .map(|p| match p.severity {
            Severity::High => 16.0,
            Severity::Medium => 10.0,
            Severity::Low => 5.0,
            Severity::Info => 2.0,
        })
        .sum();
    raw.min(75.0)
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

impl QualityReport {
    pub fn to_plain_text(&self, source: &str) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "Writing Quality Report: {source} (context: {})\n",
            self.context
        ));
        out.push_str(&format!(
            "Overall Writing Characteristics: {:.1}/100\n",
            self.overall_writing_quality
        ));
        out.push_str(&format!(
            "  Clarity: {:.1} | Readability: {:.1} | Naturalness indicator: {:.1}\n",
            self.clarity_score, self.readability_score, self.naturalness_indicator
        ));
        out.push_str(&format!(
            "  Repetition: {:.1} | Sentence variety: {:.1} | Vocabulary balance: {:.1}\n",
            self.repetition_score, self.sentence_variety_score, self.vocabulary_balance_score
        ));
        out.push_str(&format!(
            "  Transition balance: {:.1} | Structural consistency: {:.1} | Detected patterns: {}\n",
            self.transition_balance_score, self.structural_consistency_score, self.pattern_count
        ));
        out.push_str(&format!(
            "  Semantic preservation: {}\n",
            if self.semantic_preservation.passed {
                "PASSED"
            } else {
                "WARNINGS"
            }
        ));
        if let Some(sim) = self.semantic_similarity_to_original {
            out.push_str(&format!("  Lexical/semantic similarity to original: {:.3}\n", sim));
        }
        out.push_str(&format!("Note: {}\n", self.disclaimer));
        if !self.recommendations.is_empty() {
            out.push_str("Recommendations:\n");
            for r in &self.recommendations {
                out.push_str(&format!("  * {r}\n"));
            }
        }
        out
    }

    pub fn to_markdown(&self, source: &str) -> String {
        let mut out = String::new();
        out.push_str(&format!("# Writing Quality Report: `{source}`\n\n"));
        out.push_str(&format!(
            "> **Note:** {}\n\n",
            self.disclaimer
        ));
        out.push_str("| Dimension | Score (0-100) |\n| :--- | ---: |\n");
        out.push_str(&format!("| **Overall Writing Characteristics** | **{:.1}** |\n", self.overall_writing_quality));
        out.push_str(&format!("| Clarity | {:.1} |\n", self.clarity_score));
        out.push_str(&format!("| Readability | {:.1} |\n", self.readability_score));
        out.push_str(&format!("| Naturalness Indicator | {:.1} |\n", self.naturalness_indicator));
        out.push_str(&format!("| Low-Repetition Score | {:.1} |\n", self.repetition_score));
        out.push_str(&format!("| Sentence Variety | {:.1} |\n", self.sentence_variety_score));
        out.push_str(&format!("| Vocabulary Balance | {:.1} |\n", self.vocabulary_balance_score));
        out.push_str(&format!("| Transition Balance | {:.1} |\n", self.transition_balance_score));
        out.push_str(&format!("| Structural Consistency | {:.1} |\n\n", self.structural_consistency_score));
        out.push_str(&format!(
            "- **Semantic Preservation**: {}\n",
            if self.semantic_preservation.passed {
                "PASSED"
            } else {
                "WARNINGS"
            }
        ));
        out.push_str(&format!("- **Detected Patterns**: {}\n\n", self.pattern_count));
        if !self.recommendations.is_empty() {
            out.push_str("## Recommendations\n\n");
            for r in &self.recommendations {
                out.push_str(&format!("- {r}\n"));
            }
        }
        out
    }
}
