use humanizer::analyzer::ai_patterns::PatternCategory;
use humanizer::analyzer::analyze_text;
use humanizer::config::{HumanizerConfig, WritingContext};

#[test]
fn detects_robotic_ai_patterns_and_repetition() {
    let cfg = HumanizerConfig::default();
    let sample = "\
Certainly! Here is your article:

In today's fast-paced world, it is important to note that teams must unlock your full potential. \
It's not just about speed; it's about clarity, precision, and excellence. \
Moreover, the platform offers reliability, scalability, and flexibility. \
Furthermore, the platform uses cutting-edge workflows — truly remarkable tools — to pave the way for growth — every single day. \
In conclusion, only time will tell.

I hope this helps!";

    let report = analyze_text(sample, WritingContext::Blog, &cfg);
    let categories: Vec<PatternCategory> = report.patterns.iter().map(|p| p.category).collect();

    assert!(categories.contains(&PatternCategory::ChatbotFraming));
    assert!(categories.contains(&PatternCategory::GenericIntroduction));
    assert!(categories.contains(&PatternCategory::FormulaicContrast));
    assert!(categories.contains(&PatternCategory::ForcedTriad));
    assert!(categories.contains(&PatternCategory::GenericMotivational));
    assert!(categories.contains(&PatternCategory::ExcessiveTransitions));
    assert!(categories.contains(&PatternCategory::RepetitiveConclusion));
    assert!(categories.contains(&PatternCategory::ExcessiveEmDashes));
    assert!(!report.suggestions.is_empty());
}

#[test]
fn detects_repeated_sentence_openings_and_duplicate_sentences() {
    let cfg = HumanizerConfig::default();
    let sample = "\
The system processes requests quickly. \
The system validates payloads cleanly. \
The system logs errors reliably. \
The system processes requests quickly.";

    let report = analyze_text(sample, WritingContext::TechnicalDocs, &cfg);
    assert!(
        report
            .repetition
            .repeated_openings
            .iter()
            .any(|r| r.phrase == "the system" && r.count == 4),
        "Expected repeated 'the system' opening, got: {:?}",
        report.repetition.repeated_openings
    );
    assert_eq!(report.repetition.duplicate_sentences.len(), 1);
    assert!(report.repetition.repetition_index > 0.3);
}

#[test]
fn computes_readability_and_sentence_variety_metrics() {
    let cfg = HumanizerConfig::default();
    let natural = "We shipped the parser update on Tuesday. Latency dropped from 42 ms to 19 ms across three regions, which gave the checkout service breathing room during peak traffic. Next week we will audit cache eviction.";

    let report = analyze_text(natural, WritingContext::Professional, &cfg);
    assert_eq!(report.readability.sentence_count, 3);
    assert!(report.readability.word_count >= 30);
    assert!(report.readability.flesch_reading_ease > 40.0);
    assert!(report.sentence_structure.variation_coefficient > 0.25);
    assert!(!report.sentence_structure.monotonous_rhythm);
}

#[test]
fn style_flags_disable_corresponding_pattern_checks() {
    let mut cfg = HumanizerConfig::default();
    cfg.style.avoid_generic_introductions = false;
    cfg.style.avoid_chatbot_framing = false;

    let sample = "Certainly! In today's fast-paced world, teams build software.";
    let report = analyze_text(sample, WritingContext::General, &cfg);

    assert!(
        !report
            .patterns
            .iter()
            .any(|p| p.category == PatternCategory::GenericIntroduction
                || p.category == PatternCategory::ChatbotFraming)
    );
}

#[test]
fn detects_participle_tailing_paragraph_wrap_ups_and_uniform_streaks() {
    let cfg = HumanizerConfig::default();
    let sample = "\
The team redesigned the deployment pipeline, ensuring smoother weekly releases across services. \
Engineers also automated rollback checks, highlighting the value of repeatable testing steps. \
This ensures that production incidents stay rare during peak customer traffic windows. \
By doing so, reliability plays a crucial role in keeping teams confident today.";

    let report = analyze_text(sample, WritingContext::Professional, &cfg);
    let categories: Vec<PatternCategory> = report.patterns.iter().map(|p| p.category).collect();

    assert!(categories.contains(&PatternCategory::ParticipleTailing));
    assert!(categories.contains(&PatternCategory::ParagraphWrapUp));
    assert!(report.sentence_structure.max_uniform_streak >= 4);
    assert!(report.sentence_structure.monotonous_rhythm);
}
