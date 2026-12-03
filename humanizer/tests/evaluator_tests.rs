use humanizer::config::{HumanizerConfig, WritingContext};
use humanizer::evaluator::evaluate_text;
use humanizer::humanizer::humanize_text;

#[test]
fn evaluator_reports_writing_characteristics_and_non_authorship_disclaimer() {
    let cfg = HumanizerConfig::default();
    let text = "We reviewed twelve customer interviews last week. Three teams asked for CSV exports, while two wanted webhook retries. Based on that feedback, we moved exports into the March sprint.";

    let report = evaluate_text(text, None, WritingContext::Professional, &cfg);
    assert!((0.0..=100.0).contains(&report.overall_writing_quality));
    assert!((0.0..=100.0).contains(&report.clarity_score));
    assert!((0.0..=100.0).contains(&report.readability_score));
    assert!((0.0..=100.0).contains(&report.naturalness_indicator));
    assert!(report.semantic_preservation.passed);
    assert!(report.disclaimer.contains("NOT a scientifically validated authorship"));
}

#[test]
fn humanization_improves_or_maintains_quality_on_stiff_prose() {
    let cfg = HumanizerConfig::default();
    let stiff = "Certainly! It is important to note that utilization of the aforementioned methodology facilitates the implementation of an effective operational framework in order to achieve very unique outcomes. I hope this helps!";

    let before = evaluate_text(stiff, None, WritingContext::Professional, &cfg);
    let outcome = humanize_text(stiff, WritingContext::Professional, &cfg).unwrap();

    assert!(outcome.changed);
    assert!(outcome.semantic_check.passed);
    assert!(
        outcome.quality_report.overall_writing_quality >= before.overall_writing_quality,
        "Expected quality >= {:.1}, got {:.1}",
        before.overall_writing_quality,
        outcome.quality_report.overall_writing_quality
    );
}
