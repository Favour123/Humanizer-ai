pub mod clarity;
pub mod consistency;
pub mod quality;

use crate::analyzer::analyze_text;
use crate::config::{HumanizerConfig, WritingContext};
pub use quality::{build_quality_report, QualityReport, WRITING_CHARACTERISTIC_DISCLAIMER};

/// Evaluate writing characteristics and semantic preservation for `text`,
/// optionally comparing against an `original` version prior to transformation.
pub fn evaluate_text(
    text: &str,
    original: Option<&str>,
    context: WritingContext,
    config: &HumanizerConfig,
) -> QualityReport {
    let analysis = analyze_text(text, context, config);
    build_quality_report(text, original, &analysis, context, config)
}
