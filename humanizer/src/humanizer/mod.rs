pub mod rhythm;
pub mod style_rules;
pub mod vocabulary;

use crate::academic::{transform_academic, AcademicTransformReport};
use crate::analyzer::{analyze_text, AnalysisReport};
use crate::config::{HumanizerConfig, WritingContext};
use crate::conversational::apply_conversational_rules;
use crate::errors::{HumanizerError, Result};
use crate::evaluator::{evaluate_text, QualityReport};
use crate::humanizer::style_rules::apply_style_rules;
use crate::humanizer::vocabulary::{simplify_complex_language, PhraseEdit};
use crate::linguistic::normalize_unicode;
use crate::professional::apply_professional_rules;
use crate::protection::{
    mask_protected, unmask_protected, verify_semantic_preservation, SemanticInvariantReport,
};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Complete result of running the deterministic Humanizer pipeline.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HumanizationOutcome {
    pub context: WritingContext,
    pub output: String,
    pub changed: bool,
    pub rolled_back_for_safety: bool,
    pub rollback_reason: Option<String>,
    pub protected_spans_count: usize,
    pub phrase_edits: Vec<PhraseEdit>,
    pub academic_report: Option<AcademicTransformReport>,
    pub semantic_check: SemanticInvariantReport,
    pub before_analysis: AnalysisReport,
    pub after_analysis: AnalysisReport,
    pub quality_report: QualityReport,
}

/// Execute the full meaning-preserving, context-aware deterministic humanization pipeline.
pub fn humanize_text(
    input: &str,
    context: WritingContext,
    config: &HumanizerConfig,
) -> Result<HumanizationOutcome> {
    let normalized = normalize_unicode(input);
    let before_analysis = analyze_text(&normalized, context, config);
    let profile = config.effective_profile(context);

    // 1. Mask all protected spans (code, math, URLs, citations, quotes, numbers, technical terms).
    let masked = mask_protected(&normalized, config);
    let protected_spans_count = masked.spans.len();
    let mut working = masked.text.clone();
    let mut phrase_edits = Vec::new();
    let mut academic_report = None;

    // 2. Simplify unnecessarily complicated phrases when enabled.
    let should_simplify = config.transformations.simplify_complex_phrases
        && profile.simplify_complex_phrases.unwrap_or(true);
    if should_simplify {
        let (simplified, edits) = simplify_complex_language(&working, context);
        working = simplified;
        phrase_edits.extend(edits);
    }

    // 3. Apply context-specific transformations across all 13 contexts.
    match context {
        WritingContext::Academic | WritingContext::Research => {
            let mut acad_cfg = config.clone();
            if let Some(expand) = profile.expand_contractions {
                acad_cfg.academic.expand_contractions = expand;
            }
            let report = transform_academic(&working, &acad_cfg);
            working = report.text.clone();
            academic_report = Some(report);
        }
        WritingContext::Professional
        | WritingContext::Business
        | WritingContext::Email
        | WritingContext::JobApplication
        | WritingContext::Linkedin => {
            let (updated, edits) = apply_professional_rules(&working, context);
            working = updated;
            phrase_edits.extend(edits);
        }
        WritingContext::Conversational
        | WritingContext::Blog
        | WritingContext::SocialMedia
        | WritingContext::Creative => {
            let allow_contractions = profile.allow_contractions.unwrap_or(true);
            let (updated, edits) =
                apply_conversational_rules(&working, context, allow_contractions);
            working = updated;
            phrase_edits.extend(edits);
        }
        WritingContext::TechnicalDocs | WritingContext::General => {
            // Technical docs & general prose retain precision while still benefiting from
            // simplification and style cleanup below.
        }
    }

    // 4. Apply style hygiene rules (chatbot framing, redundant modifiers, em dash density).
    let (styled, style_edits) = apply_style_rules(&working, context, config);
    working = styled;
    phrase_edits.extend(style_edits);

    // 5. Restore all protected spans verbatim.
    let restored = match unmask_protected(&working, &masked.spans) {
        Ok(text) => text,
        Err(err) => {
            // Never silently destroy protected spans — roll back cleanly.
            let semantic_check = verify_semantic_preservation(&normalized, &normalized, config);
            let quality_report = evaluate_text(&normalized, Some(&normalized), context, config);
            return Ok(HumanizationOutcome {
                context,
                output: normalized.clone(),
                changed: false,
                rolled_back_for_safety: true,
                rollback_reason: Some(err.to_string()),
                protected_spans_count,
                phrase_edits: Vec::new(),
                academic_report: None,
                semantic_check,
                before_analysis: before_analysis.clone(),
                after_analysis: before_analysis,
                quality_report,
            });
        }
    };

    // 6. Verify semantic invariants against the original input.
    let semantic_check = verify_semantic_preservation(&normalized, &restored, config);
    let (final_output, rolled_back, rollback_reason) =
        if config.general.preserve_meaning && !semantic_check.passed {
            (
                normalized.clone(),
                true,
                Some(semantic_check.violations.join("; ")),
            )
        } else {
            (restored, false, None)
        };

    let changed = final_output != normalized;
    let after_analysis = analyze_text(&final_output, context, config);
    let quality_report = evaluate_text(&final_output, Some(&normalized), context, config);

    Ok(HumanizationOutcome {
        context,
        output: final_output,
        changed,
        rolled_back_for_safety: rolled_back,
        rollback_reason,
        protected_spans_count,
        phrase_edits,
        academic_report,
        semantic_check,
        before_analysis,
        after_analysis,
        quality_report,
    })
}

/// Process multiple files in parallel using Rayon.
pub fn humanize_batch_files(
    files: &[PathBuf],
    context: WritingContext,
    config: &HumanizerConfig,
) -> Result<Vec<(PathBuf, HumanizationOutcome)>> {
    files
        .par_iter()
        .map(|path| {
            let content = fs::read_to_string(path).map_err(|source| HumanizerError::IoPath {
                path: path.clone(),
                source,
            })?;
            let outcome = humanize_text(&content, context, config)?;
            Ok((path.clone(), outcome))
        })
        .collect()
}

impl HumanizationOutcome {
    pub fn to_markdown(&self, source: &str) -> String {
        let mut out = String::new();
        out.push_str(&format!("# Humanized Output: `{source}`\n\n"));
        out.push_str(&format!("- **Context**: `{}`\n", self.context));
        out.push_str(&format!("- **Modified**: {}\n", self.changed));
        out.push_str(&format!(
            "- **Protected Spans Preserved**: {}\n",
            self.protected_spans_count
        ));
        out.push_str(&format!(
            "- **Semantic Preservation Check**: {}\n",
            if self.semantic_check.passed {
                "PASSED"
            } else {
                "ROLLED BACK"
            }
        ));
        out.push_str(&format!(
            "- **Writing Quality Summary**: {:.1}/100 (characteristics score, not authorship detection)\n\n",
            self.quality_report.overall_writing_quality
        ));
        out.push_str("## Text\n\n");
        out.push_str(&self.output);
        out.push('\n');
        out
    }
}
