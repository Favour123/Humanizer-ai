use crate::analyzer::sentence_structure::analyze_sentence_structure;
use crate::config::WritingContext;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RhythmFeedback {
    pub variation_coefficient: f64,
    pub monotonous: bool,
    pub guidance: String,
}

/// Inspect sentence-length rhythm and return context-appropriate pacing feedback.
pub fn assess_rhythm(text: &str, context: WritingContext) -> RhythmFeedback {
    let report = analyze_sentence_structure(text);
    let guidance = if report.sentence_lengths.len() < 3 {
        "Passage is short; sentence rhythm variety applies primarily to multi-sentence paragraphs."
            .to_string()
    } else if report.monotonous_rhythm {
        format!(
            "Sentence lengths cluster tightly around {:.1} words (variation {:.2}). For {context} writing, mix shorter punchy sentences with longer detailed ones.",
            report.mean_length, report.variation_coefficient
        )
    } else {
        format!(
            "Healthy sentence-length variety (min {}, mean {:.1}, max {}, variation {:.2}).",
            report.min_length, report.mean_length, report.max_length, report.variation_coefficient
        )
    };

    RhythmFeedback {
        variation_coefficient: report.variation_coefficient,
        monotonous: report.monotonous_rhythm,
        guidance,
    }
}
